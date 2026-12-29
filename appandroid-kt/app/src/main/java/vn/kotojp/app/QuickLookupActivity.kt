package vn.kotojp.app

import android.content.Intent
import android.os.Bundle
import android.speech.tts.TextToSpeech
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.glance.appwidget.updateAll
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.QuickLookupResult
import vn.kotojp.app.data.KotoCoreInitializer
import vn.kotojp.app.data.KotoCoreLease
import vn.kotojp.app.ui.theme.KotoTheme
import vn.kotojp.app.widget.KotoJpWidget
import java.util.Locale

class QuickLookupActivity : ComponentActivity(), TextToSpeech.OnInitListener {
    @Volatile
    private var coreLease: KotoCoreLease? = null
    @Volatile
    private var destroyed = false
    private var tts: TextToSpeech? = null
    @Volatile
    private var ttsReady = false

    @OptIn(ExperimentalMaterial3Api::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val initialText = when (intent?.action) {
            Intent.ACTION_PROCESS_TEXT -> intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString()
            Intent.ACTION_SEND -> intent.getStringExtra(Intent.EXTRA_TEXT)
            else -> ""
        }?.trim().orEmpty().take(64)

        tts = TextToSpeech(this, this)

        setContent {
            var query by rememberSaveable { mutableStateOf(initialText) }
            var loading by remember { mutableStateOf(true) }
            var initError by remember { mutableStateOf<String?>(null) }
            var result by remember { mutableStateOf<QuickLookupResult?>(null) }
            var toast by remember { mutableStateOf("") }
            var dark by remember { mutableStateOf(false) }
            var leaseState by remember { mutableStateOf<KotoCoreLease?>(null) }
            val scope = rememberCoroutineScope()

            LaunchedEffect(Unit) {
                try {
                    val (openedLease, isDark, initialRes) = withContext(Dispatchers.IO) {
                        val lease = KotoCoreInitializer.openAndSeed(
                            context = this@QuickLookupActivity,
                            isCancelled = { destroyed }
                        )
                        try {
                            val (d, r) = lease.withCore { core ->
                                (core.getSetting("theme_mode") == "dark") to
                                    core.quickLookupFiltered(query, 0, -1, 12, 0)
                            }
                            Triple(lease, d, r)
                        } catch (t: Throwable) {
                            runCatching { lease.close() }
                            throw t
                        }
                    }
                    if (destroyed) {
                        runCatching { openedLease.close() }
                        return@LaunchedEffect
                    }
                    coreLease = openedLease
                    leaseState = openedLease
                    dark = isDark
                    result = initialRes
                    loading = false
                } catch (e: CancellationException) {
                    throw e
                } catch (e: UnsatisfiedLinkError) {
                    runCatching { android.util.Log.w("QuickLookupActivity", "native lib load failed", e) }
                    initError = "Thiếu thư viện lõi KotoJP trên thiết bị này."
                    loading = false
                } catch (e: Exception) {
                    initError = e.message ?: "Không thể khởi tạo từ điển tra nhanh."
                    loading = false
                }
            }

            LaunchedEffect(query, leaseState) {
                val lease = leaseState ?: return@LaunchedEffect
                delay(120)
                try {
                    result = withContext(Dispatchers.IO) {
                        lease.withCore { core ->
                            core.quickLookupFiltered(query, 0, -1, 12, 0)
                        }
                    }
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    toast = "Lỗi tra cứu: ${e.message ?: "Không xác định"}"
                }
            }

            KotoTheme(darkTheme = dark) {
                val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
                ModalBottomSheet(onDismissRequest = { finish() }, sheetState = sheetState) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .navigationBarsPadding()
                            .verticalScroll(rememberScrollState())
                            .padding(horizontal = 20.dp, vertical = 8.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Text("Tra nhanh KotoJP", fontWeight = FontWeight.Bold, fontSize = 18.sp)
                        OutlinedTextField(
                            value = query,
                            onValueChange = { query = it.take(64) },
                            placeholder = { Text("Kanji, Kana, Romaji, Anh, Việt...") },
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth()
                        )
                        if (loading) {
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(vertical = 16.dp),
                                horizontalArrangement = Arrangement.Center
                            ) {
                                CircularProgressIndicator(modifier = Modifier.size(24.dp))
                            }
                        } else if (initError != null) {
                            Text(initError.orEmpty(), color = MaterialTheme.colorScheme.error, fontSize = 13.5.sp)
                        } else {
                            result?.deinflections?.firstOrNull()?.let { d ->
                                Surface(
                                    color = MaterialTheme.colorScheme.primaryContainer,
                                    shape = RoundedCornerShape(10.dp)
                                ) {
                                    Text(
                                        "Tách thể: '${d.surface}' → ${d.baseForm} (${d.reason})",
                                        fontSize = 12.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        color = MaterialTheme.colorScheme.onPrimaryContainer,
                                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)
                                    )
                                }
                            }
                            if (toast.isNotBlank()) {
                                Text(toast, fontSize = 12.5.sp, color = MaterialTheme.colorScheme.primary, fontWeight = FontWeight.Bold)
                            }
                            val entries = result?.entries.orEmpty()
                            if (entries.isEmpty()) {
                                Text("Không tìm thấy từ phù hợp.", color = MaterialTheme.colorScheme.onSurfaceVariant)
                            } else {
                                entries.take(6).forEach { e: DictEntry ->
                                    Card(
                                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                                        shape = RoundedCornerShape(14.dp),
                                        modifier = Modifier.fillMaxWidth()
                                    ) {
                                        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                            Row(
                                                modifier = Modifier.fillMaxWidth(),
                                                horizontalArrangement = Arrangement.SpaceBetween,
                                                verticalAlignment = Alignment.CenterVertically
                                            ) {
                                                val header = if (e.hiragana.isNotBlank() && e.hiragana != e.kanji) {
                                                    "${e.kanji}  (${e.hiragana})"
                                                } else {
                                                    e.kanji
                                                }
                                                Text(header, fontWeight = FontWeight.Bold, fontSize = 16.sp, modifier = Modifier.weight(1f))
                                                Text(if (e.level == "EXP") "Mở rộng" else e.level, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.primary)
                                            }
                                            val m = e.meaningVi.ifBlank { e.meaningEn }
                                            Text(m, fontSize = 13.5.sp, fontWeight = FontWeight.Medium)
                                            if (e.meaningVi.isNotBlank() && e.meaningEn.isNotBlank()) {
                                                Text("EN: ${e.meaningEn}", fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                            }
                                            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                                OutlinedButton(onClick = {
                                                    if (ttsReady) {
                                                        tts?.setSpeechRate(0.95f)
                                                        tts?.speak(e.hiragana.ifBlank { e.kanji }, TextToSpeech.QUEUE_FLUSH, null, "ql_${System.currentTimeMillis()}")
                                                    } else {
                                                        toast = "Điện thoại chưa có giọng đọc tiếng Nhật."
                                                    }
                                                }) {
                                                    Icon(painterResource(R.drawable.ic_ui_speaker), contentDescription = null, modifier = Modifier.size(16.dp))
                                                    Text(" Nghe", fontSize = 12.sp)
                                                }
                                                if (!e.isInSrs) {
                                                    Button(onClick = {
                                                        val lease = coreLease ?: return@Button
                                                        scope.launch {
                                                            try {
                                                                val updated = withContext(Dispatchers.IO) {
                                                                    lease.withCore { core ->
                                                                        core.mineDictEntryToSrs(e.id)
                                                                    }
                                                                    try {
                                                                        KotoJpWidget().updateAll(applicationContext)
                                                                    } catch (wEx: CancellationException) {
                                                                        throw wEx
                                                                    } catch (wEx: Exception) {
                                                                        runCatching { android.util.Log.w("QuickLookupActivity", "widget refresh failed", wEx) }
                                                                    }
                                                                    lease.withCore { core ->
                                                                        core.quickLookupFiltered(query, 0, -1, 12, 0)
                                                                    }
                                                                }
                                                                toast = "Đã thêm '${e.kanji}' vào thẻ ôn SRS!"
                                                                result = updated
                                                            } catch (ex: CancellationException) {
                                                                throw ex
                                                            } catch (ex: Exception) {
                                                                toast = "Không thể thêm vào SRS: ${ex.message ?: "Lỗi"}"
                                                            }
                                                        }
                                                    }) {
                                                        Icon(painterResource(R.drawable.ic_ui_plus), contentDescription = null, modifier = Modifier.size(16.dp))
                                                        Text(" Thêm SRS", fontSize = 12.sp)
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            val res = tts?.setLanguage(Locale.JAPANESE)
            ttsReady = res != TextToSpeech.LANG_MISSING_DATA && res != TextToSpeech.LANG_NOT_SUPPORTED
        }
    }

    override fun onDestroy() {
        destroyed = true
        tts?.stop()
        tts?.shutdown()
        try {
            coreLease?.close()
        } catch (e: Exception) {
            runCatching { android.util.Log.w("QuickLookupActivity", "core lease release failed", e) }
        }
        coreLease = null
        super.onDestroy()
    }
}
