package com.vphone.android

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.FileProvider
import com.vphone.android.ui.CheckUi
import com.vphone.android.ui.DiagnosticsScreen
import com.vphone.android.ui.DiagnosticsUi
import com.vphone.android.ui.VphoneTheme
import org.json.JSONObject
import java.io.File
import kotlin.concurrent.thread

/**
 * Checks of this device that need no VM: the native side runs generated code, draws with the
 * bundled GPU driver and reads the pixels back, and maps memory as a VM does
 * (`vphone-native/src/diagnostics`). Not while a VM runs: both would use the GPU and the memory.
 */
class DiagnosticsActivity : ComponentActivity() {
    private var ui by mutableStateOf(DiagnosticsUi())
    private var report = ""

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        setContent {
            VphoneTheme { DiagnosticsScreen(ui, onRun = ::runChecks, onShare = ::share, onBack = ::finish) }
        }
    }

    private fun runChecks() {
        if (ui.running) return
        if (App.state().optString("phase") in setOf("booting", "unlocking", "running", "stopping")) {
            Toast.makeText(this, "Matikan VM dulu, lalu jalankan diagnostik", Toast.LENGTH_LONG).show()
            return
        }
        ui = DiagnosticsUi(running = true)
        val app = "Aplikasi ${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE}, ${BuildConfig.BUILD_TYPE})\n" +
            "Perangkat ${Build.MANUFACTURER} ${Build.MODEL} (${Build.DEVICE}), SoC ${Build.SOC_MODEL}\n" +
            "Android ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT}), ${Build.DISPLAY}"
        thread(name = "diagnostics") {
            val result = runCatching { JSONObject(Native.diagnostics(app)) }
            runOnUiThread {
                val json = result.getOrNull()
                val list = json?.optJSONArray("checks")
                if (list == null) {
                    val why = result.exceptionOrNull()?.message ?: json?.optString("error").orEmpty()
                    ui = DiagnosticsUi(checks = listOf(CheckUi("Diagnostik", "gagal", why)))
                } else {
                    report = json.getString("report")
                    ui = DiagnosticsUi(
                        checks = (0 until list.length()).map { list.getJSONObject(it) }
                            .map { CheckUi(it.getString("title"), it.getString("outcome"), it.getString("detail")) },
                    )
                }
            }
        }
    }

    private fun share() {
        if (report.isEmpty()) return
        val file = File(cacheDir, "shared-logs/vphone-diagnostik.txt")
        val written = runCatching {
            file.parentFile?.mkdirs()
            file.writeText(report)
        }
        written.exceptionOrNull()?.let {
            Toast.makeText(this, "Laporan tidak dapat ditulis: ${it.message}", Toast.LENGTH_LONG).show()
            return
        }
        val send = Intent(Intent.ACTION_SEND).setType("text/plain")
            .putExtra(Intent.EXTRA_STREAM, FileProvider.getUriForFile(this, "$packageName.logs", file))
            .putExtra(Intent.EXTRA_SUBJECT, "Laporan diagnostik VPhone-Android")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivity(Intent.createChooser(send, "Bagikan laporan"))
    }
}
