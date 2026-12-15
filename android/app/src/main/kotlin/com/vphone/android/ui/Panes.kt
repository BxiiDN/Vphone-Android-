package com.vphone.android.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** From this width a screen's content is in two columns: a tablet held in landscape. */
private val TWO_COLUMNS_FROM = 840.dp

/**
 * A screen's content over its whole width: [first] above [second] on a phone or a tablet held in
 * portrait, side by side where there is room. Both scroll as one.
 */
@Composable
fun Panes(
    modifier: Modifier = Modifier,
    spacing: Dp = 0.dp,
    first: @Composable ColumnScope.() -> Unit,
    second: @Composable ColumnScope.() -> Unit,
) {
    BoxWithConstraints(modifier.fillMaxSize()) {
        val wide = maxWidth >= TWO_COLUMNS_FROM
        val page = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, bottom = 32.dp)
        val rows = Arrangement.spacedBy(spacing)
        if (wide) {
            Row(page, horizontalArrangement = Arrangement.spacedBy(24.dp)) {
                Column(Modifier.weight(1f), verticalArrangement = rows, content = first)
                Column(Modifier.weight(1f), verticalArrangement = rows, content = second)
            }
        } else {
            Column(page, verticalArrangement = rows) {
                first()
                second()
            }
        }
    }
}
