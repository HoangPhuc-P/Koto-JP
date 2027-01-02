package vn.kotojp.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import vn.kotojp.app.KotoJpViewModel
import vn.kotojp.app.state.UiState

internal const val MAX_BACKUP_IMPORT_BYTES = 32 * 1024 * 1024

@Composable
fun StatsScreen(
    state: UiState,
    vm: KotoJpViewModel,
    onPracticeLeeches: () -> Unit,
    onOpenWordInDict: (String) -> Unit,
    modifier: Modifier = Modifier
) {
    Column(
        modifier = modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        OverviewAndMasteryCards(state = state)
        LeechWordsCard(
            state = state,
            vm = vm,
            onPracticeLeeches = onPracticeLeeches,
            onOpenWordInDict = onOpenWordInDict
        )
    }
}
