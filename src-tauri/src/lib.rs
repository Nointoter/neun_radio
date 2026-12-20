//! Tauri-обёртка neunRadio: окно, WebView и локальный аудиоретранслятор.
//!
//! Каталог, плеер и настройки живут во фронтенде (`src/`). Сетевые потоки
//! забирает Rust: он отдаёт WebView обычный HTTP без CORS-ограничений и без
//! ICY-метаданных, а `src/audio_engine.js` подаёт эти байты в MediaSource.

use std::time::Duration;

use reqwest::header::{ACCEPT_ENCODING, CONTENT_TYPE};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const REQUEST_LIMIT: usize = 16 * 1024;
const ACCEPT_TIMEOUT: Duration = Duration::from_secs(30);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const CHUNK_TIMEOUT: Duration = Duration::from_secs(15);

const CORS_HEADERS: &str = "Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, OPTIONS\r\nAccess-Control-Allow-Headers: *\r\nAccess-Control-Expose-Headers: Content-Type\r\n";

#[tauri::command]
async fn stream_proxy_url(url: String) -> Result<String, String> {
    let parsed = reqwest::Url::parse(&url).map_err(|error| format!("Некорректный адрес: {error}"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Поддерживаются только HTTP(S)-потоки".to_string());
    }

    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::limited(8))
        .user_agent("neunRadio/0.1")
        .build()
        .map_err(|error| format!("HTTP-клиент: {error}"))?;

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|error| format!("Локальный порт: {error}"))?;
    let port = listener
        .local_addr()
        .map_err(|error| format!("Адрес ретранслятора: {error}"))?
        .port();

    let _ = tauri::async_runtime::spawn(async move {
        accept_loop(listener, client, url).await;
    });

    Ok(format!("http://127.0.0.1:{port}/stream"))
}

async fn accept_loop(listener: TcpListener, client: reqwest::Client, target: String) {
    loop {
        match tokio::time::timeout(ACCEPT_TIMEOUT, listener.accept()).await {
            Ok(Ok((mut stream, _))) => {
                if let Err(error) = serve_connection(&mut stream, &client, &target).await {
                    eprintln!("[stream relay] {error}");
                }
            }
            Ok(Err(error)) => {
                eprintln!("[stream relay] accept: {error}");
                break;
            }
            Err(_) => break,
        }
    }
}

async fn serve_connection(
    stream: &mut TcpStream,
    client: &reqwest::Client,
    target: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let _ = stream.set_nodelay(true);
    let Some(request) = read_request(stream).await? else {
        return Ok(());
    };
    let first_line = request.lines().next().unwrap_or_default();
    let method = first_line.split_whitespace().next().unwrap_or_default();

    if method == "OPTIONS" {
        stream
            .write_all(
                format!(
                    "HTTP/1.1 204 No Content\r\n{CORS_HEADERS}Content-Length: 0\r\nConnection: close\r\n\r\n"
                )
                .as_bytes(),
            )
            .await?;
        let _ = stream.shutdown().await;
        return Ok(());
    }
    if method != "GET" {
        write_plain_error(stream, 405, "Method Not Allowed", "Только GET").await?;
        return Ok(());
    }

    let mut upstream = client
        .get(target)
        .header(ACCEPT_ENCODING, "identity")
        .send()
        .await?;

    if !upstream.status().is_success() {
        let status = upstream.status().as_u16();
        eprintln!("[stream relay] upstream {status}");
        write_plain_error(stream, 502, "Bad Gateway", "Станция не отдала поток").await?;
        return Ok(());
    }

    let raw_content_type = upstream
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("audio/mpeg");
    let content_type: String = raw_content_type
        .chars()
        .filter(|letter| !matches!(letter, '\r' | '\n'))
        .take(128)
        .collect();

    stream
        .write_all(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\n{CORS_HEADERS}Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .await?;
    stream.flush().await?;

    loop {
        match tokio::time::timeout(CHUNK_TIMEOUT, upstream.chunk()).await {
            Ok(Ok(Some(chunk))) => {
                if chunk.is_empty() {
                    continue;
                }
                stream.write_all(format!("{:X}\r\n", chunk.len()).as_bytes()).await?;
                stream.write_all(&chunk).await?;
                stream.write_all(b"\r\n").await?;
                stream.flush().await?;
            }
            Ok(Ok(None)) => break,
            Ok(Err(error)) => {
                eprintln!("[stream relay] upstream body: {error}");
                break;
            }
            Err(_) => {
                eprintln!("[stream relay] upstream stall");
                break;
            }
        }
    }

    // Даже при обрыве закрываем chunked-ответ корректно: клиент увидит конец
    // потока и покажет «Поток оборвался», а не бесконечную загрузку.
    let _ = stream.write_all(b"0\r\n\r\n").await;
    let _ = stream.flush().await;
    let _ = stream.shutdown().await;
    Ok(())
}

async fn read_request(stream: &mut TcpStream) -> std::io::Result<Option<String>> {
    let mut request = Vec::with_capacity(1024);
    let mut buffer = [0_u8; 1024];
    loop {
        let read = tokio::time::timeout(REQUEST_TIMEOUT, stream.read(&mut buffer))
            .await
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::TimedOut, "request timeout"))??;
        if read == 0 {
            return Ok(None);
        }
        request.extend_from_slice(&buffer[..read]);
        if request.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
        if request.len() > REQUEST_LIMIT {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "request too large",
            ));
        }
    }
    Ok(Some(String::from_utf8_lossy(&request).into_owned()))
}

async fn write_plain_error(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    text: &str,
) -> std::io::Result<()> {
    let body = text.as_bytes();
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain; charset=utf-8\r\n{CORS_HEADERS}Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes()).await?;
    stream.write_all(body).await?;
    stream.flush().await?;
    let _ = stream.shutdown().await;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![stream_proxy_url])
        .run(tauri::generate_context!())
        .expect("error while running neunRadio");
}
