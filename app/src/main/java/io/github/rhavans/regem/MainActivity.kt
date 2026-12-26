package io.github.rhavans.regem

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private val Bg = Color(0xFF111417)
private val Amber = Color(0xFFE8B33D)
private val Ink = Color(0xFFF2F4F6)
private val Muted = Color(0xFF9AA6B2)
private val Panel = Color(0xFF1B2128)
private val Bad = Color(0xFFFF8A80)
private val Good = Color(0xFF7BD88F)

private data class StepUi(val step: SetupStep, val label: String, val detail: String, val state: String)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            RegemSetupApp()
        }
    }
}

@Composable
private fun RegemSetupApp() {
    val context = LocalContext.current
    val installer = remember { RuntimeInstaller(context.applicationContext) }
    val scope = rememberCoroutineScope()
    val logs = remember { mutableStateListOf<String>() }
    val steps = remember {
        mutableStateListOf(
            StepUi(SetupStep.GLIBC, "Runtime libraries", "Bundled with the app. No download.", "waiting"),
            StepUi(SetupStep.DOWNLOAD, "OpenCode engine", "Download ${RuntimeInstaller.formatSize(RuntimeInstaller.OPENCODE_SIZE)} and verify its checksum.", "waiting"),
            StepUi(SetupStep.EXTRACT, "Install engine", "Unpack the verified package.", "waiting"),
            StepUi(SetupStep.VERIFY, "Version check", "Run opencode --version on this phone.", "waiting")
        )
    }
    var version by remember { mutableStateOf<String?>(null) }
    var checking by remember { mutableStateOf(true) }
    var running by remember { mutableStateOf(false) }
    var errorText by remember { mutableStateOf<String?>(null) }
    var downloadDone by remember { mutableStateOf(0L) }
    var downloadTotal by remember { mutableStateOf(RuntimeInstaller.OPENCODE_SIZE) }
    var showMetered by remember { mutableStateOf(false) }
    var copied by remember { mutableStateOf(false) }
    val supported = remember { Build.SUPPORTED_ABIS?.contains("arm64-v8a") == true }

    fun log(line: String) {
        scope.launch(Dispatchers.Main) { logs.add(line) }
    }

    fun setStep(step: SetupStep, state: String, detail: String? = null) {
        scope.launch(Dispatchers.Main) {
            val idx = steps.indexOfFirst { it.step == step }
            if (idx >= 0) {
                val old = steps[idx]
                steps[idx] = old.copy(state = state, detail = detail ?: old.detail)
            }
        }
    }

    fun copyLogs() {
        val text = buildString {
            appendLine("REGEM setup log")
            appendLine("OpenCode pinned version: ${RuntimeInstaller.OPENCODE_VERSION}")
            appendLine("Download size bytes: ${RuntimeInstaller.OPENCODE_SIZE}")
            errorText?.let { appendLine("Error: $it") }
            logs.forEach { appendLine(it) }
        }
        val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText("REGEM setup log", text))
        copied = true
        scope.launch {
            kotlinx.coroutines.delay(2000)
            copied = false
        }
    }

    fun runPipeline() {
        if (running) return
        running = true
        errorText = null
        downloadDone = 0L
        scope.launch(Dispatchers.IO) {
            var current = SetupStep.GLIBC
            try {
                current = SetupStep.GLIBC
                setStep(current, "working", "Extracting bundled libraries")
                withContext(Dispatchers.IO) { installer.installGlibc { log(it) } }
                setStep(current, "done", "Runtime libraries ready")

                if (!installer.isBinaryReady()) {
                    current = SetupStep.DOWNLOAD
                    setStep(current, "working", "Downloading ${RuntimeInstaller.formatSize(RuntimeInstaller.OPENCODE_SIZE)}")
                    withContext(Dispatchers.IO) {
                        installer.download(
                            onProgress = { done, total ->
                                scope.launch(Dispatchers.Main) {
                                    downloadDone = done
                                    downloadTotal = if (total > 0) total else RuntimeInstaller.OPENCODE_SIZE
                                }
                            },
                            log = { log(it) }
                        )
                    }
                    setStep(current, "done", "Download verified by SHA-512")
                } else {
                    setStep(SetupStep.DOWNLOAD, "done", "Engine already on this phone. No download.")
                }

                current = SetupStep.EXTRACT
                setStep(current, "working", "Unpacking the engine binary")
                withContext(Dispatchers.IO) { installer.installBinary { log(it) } }
                setStep(current, "done", "Engine installed")

                current = SetupStep.VERIFY
                setStep(current, "working", "Running opencode --version")
                val output = withContext(Dispatchers.IO) { installer.runVersion { log(it) } }
                setStep(current, "done", output)
                withContext(Dispatchers.Main) {
                    version = output
                    running = false
                }
            } catch (e: Exception) {
                setStep(current, "failed", e.message ?: "Setup failed")
                withContext(Dispatchers.Main) {
                    errorText = e.message ?: "Setup failed for an unknown reason."
                    running = false
                }
                log("FAILED at $current: ${e.message}")
            }
        }
    }

    LaunchedEffect(Unit) {
        if (!supported) {
            checking = false
            return@LaunchedEffect
        }
        val existing = withContext(Dispatchers.IO) {
            if (installer.isBinaryReady() && installer.isGlibcReady()) {
                try {
                    installer.runVersion { }
                } catch (e: Exception) {
                    log("Existing engine failed its version check: ${e.message}")
                    null
                }
            } else {
                null
            }
        }
        if (existing != null) {
            version = existing
            steps.forEachIndexed { index, step ->
                steps[index] = step.copy(state = "done")
            }
            log("Existing install verified: $existing")
        }
        checking = false
    }

    fun startPressed() {
        if (!installer.isBinaryReady() && installer.isMeteredNetwork()) {
            showMetered = true
        } else {
            runPipeline()
        }
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Bg)
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(24.dp)
        ) {
            Text("REGEM", color = Amber, fontSize = 30.sp, fontWeight = FontWeight.Bold)
            Text(
                "Setup installs the OpenCode engine on this phone.",
                color = Muted,
                fontSize = 15.sp,
                modifier = Modifier.padding(top = 6.dp, bottom = 20.dp)
            )

            if (!supported) {
                Text(
                    "This build needs an arm64 phone. This phone reports: ${Build.SUPPORTED_ABIS?.joinToString(", ") ?: "unknown"}.",
                    color = Bad,
                    fontSize = 16.sp
                )
            } else if (checking) {
                Text("Checking for an installed engine...", color = Ink, fontSize = 16.sp)
            } else if (version != null) {
                Text("Engine ready", color = Good, fontSize = 22.sp, fontWeight = FontWeight.Bold)
                Text(
                    version ?: "",
                    color = Ink,
                    fontSize = 20.sp,
                    modifier = Modifier.padding(top = 10.dp, bottom = 14.dp)
                )
                Text("Engine file: ${installer.binary.absolutePath}", color = Muted, fontSize = 13.sp)
                Text("Engine size: ${RuntimeInstaller.formatSize(installer.binary.length())}", color = Muted, fontSize = 13.sp)
                if (errorText != null) {
                    ErrorCard(errorText ?: "")
                }
                BigButton(
                    text = if (running) "Checking..." else "Check version again",
                    enabled = !running,
                    onClick = { runPipeline() }
                )
            } else {
                steps.forEach { step ->
                    StepRow(step)
                }

                if (running) {
                    Column(modifier = Modifier.padding(top = 16.dp)) {
                        val fraction = if (downloadTotal > 0) {
                            (downloadDone.toFloat() / downloadTotal.toFloat()).coerceIn(0f, 1f)
                        } else {
                            0f
                        }
                        LinearProgressIndicator(
                            progress = { fraction },
                            modifier = Modifier.fillMaxWidth(),
                            color = Amber,
                            trackColor = Panel
                        )
                        Text(
                            "${RuntimeInstaller.formatSize(downloadDone)} of ${RuntimeInstaller.formatSize(downloadTotal)}",
                            color = Muted,
                            fontSize = 13.sp,
                            modifier = Modifier.padding(top = 8.dp)
                        )
                    }
                }

                if (errorText != null) {
                    ErrorCard(errorText ?: "")
                }

                BigButton(
                    text = when {
                        running -> "Setting up..."
                        errorText != null -> "Retry setup"
                        else -> "Download OpenCode (${RuntimeInstaller.formatSize(RuntimeInstaller.OPENCODE_SIZE)})"
                    },
                    enabled = !running,
                    onClick = { startPressed() }
                )
                Text(
                    "Download size ${RuntimeInstaller.formatSize(RuntimeInstaller.OPENCODE_SIZE)} plus the engine unpacked size. The checksum is verified before anything installs.",
                    color = Muted,
                    fontSize = 13.sp,
                    modifier = Modifier.padding(top = 10.dp)
                )
            }

            if (copied) {
                Text("Logs copied to clipboard.", color = Good, fontSize = 14.sp, modifier = Modifier.padding(top = 16.dp))
            }
            TextButton(onClick = { copyLogs() }, modifier = Modifier.padding(top = 12.dp)) {
                Text("Copy logs", color = Amber, fontSize = 16.sp)
            }
            if (logs.isNotEmpty()) {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(Panel)
                        .padding(12.dp)
                        .padding(top = 8.dp)
                ) {
                    logs.takeLast(12).forEach { line ->
                        Text(line, color = Muted, fontSize = 12.sp)
                    }
                }
            }
        }
    }

    if (showMetered) {
        AlertDialog(
            onDismissRequest = { showMetered = false },
            title = { Text("Download on mobile data?") },
            text = {
                Text(
                    "OpenCode ${RuntimeInstaller.OPENCODE_VERSION} is ${RuntimeInstaller.formatSize(RuntimeInstaller.OPENCODE_SIZE)}. This phone reports a metered connection."
                )
            },
            confirmButton = {
                TextButton(onClick = {
                    showMetered = false
                    runPipeline()
                }) { Text("Download") }
            },
            dismissButton = {
                TextButton(onClick = { showMetered = false }) { Text("Not now") }
            }
        )
    }
}

@Composable
private fun StepRow(step: StepUi) {
    val mark = when (step.state) {
        "done" -> "Done"
        "working" -> "Working"
        "failed" -> "Failed"
        else -> "Waiting"
    }
    val markColor = when (step.state) {
        "done" -> Good
        "failed" -> Bad
        "working" -> Amber
        else -> Muted
    }
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 10.dp),
        verticalAlignment = Alignment.Top
    ) {
        Text(mark, color = markColor, fontSize = 13.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(top = 2.dp, end = 14.dp))
        Column {
            Text(step.label, color = Ink, fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
            Text(step.detail, color = Muted, fontSize = 13.sp, modifier = Modifier.padding(top = 3.dp))
        }
    }
}

@Composable
private fun ErrorCard(message: String) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .background(Panel)
            .padding(14.dp)
            .padding(top = 16.dp)
    ) {
        Text("Something failed", color = Bad, fontSize = 16.sp, fontWeight = FontWeight.Bold)
        Text(message, color = Ink, fontSize = 14.sp, modifier = Modifier.padding(top = 6.dp))
    }
}

@Composable
private fun BigButton(text: String, enabled: Boolean, onClick: () -> Unit) {
    Button(
        onClick = onClick,
        enabled = enabled,
        modifier = Modifier
            .fillMaxWidth()
            .padding(top = 20.dp)
            .heightIn(min = 56.dp),
        colors = ButtonDefaults.buttonColors(containerColor = Amber, contentColor = Color(0xFF14181D))
    ) {
        Text(text, fontSize = 17.sp, fontWeight = FontWeight.Bold)
    }
}
