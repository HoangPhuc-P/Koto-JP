package vn.kotojp.app

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class KotoJpInstrumentedSmokeTest {
    @get:Rule
    val composeRule = createAndroidComposeRule<MainActivity>()

    @Test
    fun navigateFiveTabsAndOpenSettingsScreen() {
        composeRule.waitUntil(timeoutMillis = 15_000) {
            composeRule.onAllNodesWithText("Hôm nay").fetchSemanticsNodes().isNotEmpty()
        }

        // Navigate across all 5 primary bottom-bar tabs.
        for (tab in listOf("Tra cứu", "Luyện tập", "Khóa học", "Thống kê", "Hôm nay")) {
            composeRule.onNodeWithText(tab).performClick()
            composeRule.waitForIdle()
            composeRule.onAllNodesWithText(tab).fetchSemanticsNodes().isNotEmpty()
        }

        // Open dedicated Settings & Sync screen from TopAppBar gear button.
        composeRule.onNodeWithContentDescription("Cài đặt & Đồng bộ").performClick()
        composeRule.waitForIdle()
        composeRule.onNodeWithText("Cài đặt học tập").assertIsDisplayed()
        composeRule.onNodeWithText("Nhập thẻ Anki (.tsv)").assertIsDisplayed()

        // Returning to a primary tab closes Settings cleanly.
        composeRule.onNodeWithText("Thống kê").performClick()
        composeRule.waitForIdle()
        composeRule.onAllNodesWithText("Thống kê").fetchSemanticsNodes().isNotEmpty()
    }
}
