package app.magpie.browser.menu

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.magpie.browser.settings.Edge
import app.magpie.browser.settings.MenuSide
import app.magpie.browser.theme.FloatingPanel

private val WIDTH = 260.dp

@Composable
fun Floating(side: MenuSide, edge: Edge, onDismiss: () -> Unit, onBack: () -> Unit = onDismiss, content: @Composable ColumnScope.() -> Unit) {
    FloatingPanel(side, edge, WIDTH, onDismiss, onBack) {
        Column(Modifier.verticalScroll(rememberScrollState()).padding(PANEL_PADDING), content = content)
    }
}
