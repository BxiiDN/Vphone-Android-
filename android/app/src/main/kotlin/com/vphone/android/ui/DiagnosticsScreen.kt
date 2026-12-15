package com.vphone.android.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MediumFlexibleTopAppBar
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SegmentedListItem
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.unit.dp

/** [outcome] is the native side's: `lulus`, `gagal`, `perhatian` or `info`. */
class CheckUi(val title: String, val outcome: String, val detail: String)

class DiagnosticsUi(val running: Boolean = false, val checks: List<CheckUi> = emptyList())

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun DiagnosticsScreen(ui: DiagnosticsUi, onRun: () -> Unit, onShare: () -> Unit, onBack: () -> Unit) {
    val scroll = TopAppBarDefaults.exitUntilCollapsedScrollBehavior()
    Scaffold(
        modifier = Modifier.nestedScroll(scroll.nestedScrollConnection),
        topBar = {
            MediumFlexibleTopAppBar(
                title = { Text("Diagnostik perangkat") },
                navigationIcon = {
                    IconButton(onClick = onBack) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Kembali") }
                },
                scrollBehavior = scroll,
            )
        },
    ) { inner ->
        Box(Modifier.fillMaxSize().padding(inner), contentAlignment = Alignment.TopCenter) {
            LazyColumn(
                modifier = Modifier.widthIn(max = 720.dp).fillMaxWidth().padding(horizontal = 16.dp),
                verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap),
            ) {
                item {
                    Text(
                        "Menguji CPU, JIT, RAM, penyimpanan, dan rendering GPU perangkat ini. Tidak perlu firmware atau VM. " +
                            "Lulus di sini belum berarti iOS bisa boot.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                item {
                    Row(Modifier.padding(vertical = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Button(onClick = onRun, enabled = !ui.running) { Text(if (ui.checks.isEmpty()) "Jalankan diagnostik" else "Ulangi") }
                        if (ui.checks.isNotEmpty()) OutlinedButton(onClick = onShare) { Text("Bagikan laporan") }
                    }
                }
                if (ui.running) item { LinearProgressIndicator(Modifier.fillMaxWidth().padding(vertical = 12.dp)) }
                itemsIndexed(ui.checks) { i, c ->
                    val colors = MaterialTheme.colorScheme
                    val (word, color) = when (c.outcome) {
                        "lulus" -> "Lulus" to colors.primary
                        "gagal" -> "Gagal" to colors.error
                        "perhatian" -> "Perhatian" to colors.tertiary
                        else -> "Info" to colors.onSurfaceVariant
                    }
                    SegmentedListItem(
                        shapes = ListItemDefaults.segmentedShapes(i, ui.checks.size),
                        colors = ListItemDefaults.segmentedColors(containerColor = colors.surfaceContainer),
                        supportingContent = { Text(c.detail) },
                        trailingContent = { Text(word, color = color, style = MaterialTheme.typography.labelLarge) },
                    ) { Text(c.title) }
                }
            }
        }
    }
}
