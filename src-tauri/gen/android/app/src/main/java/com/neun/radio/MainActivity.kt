package com.neun.radio

import android.content.Context
import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
  private external fun initRustlsVerifier(context: Context)

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    // Библиотека нужна до super.onCreate(), пока Tauri не начал сетевые запросы.
    // reqwest проверяет HTTPS-сертификаты через системный верификатор Android.
    System.loadLibrary("neun_radio_lib")
    initRustlsVerifier(applicationContext)
    super.onCreate(savedInstanceState)
  }
}
