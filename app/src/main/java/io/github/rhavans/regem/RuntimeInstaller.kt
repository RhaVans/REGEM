package io.github.rhavans.regem

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import org.apache.commons.compress.archivers.tar.TarArchiveInputStream
import org.tukaani.xz.XZInputStream
import java.io.File
import java.io.FileOutputStream
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.TimeUnit
import java.util.zip.GZIPInputStream

enum class SetupStep { GLIBC, DOWNLOAD, EXTRACT, VERIFY }

class RuntimeInstaller(private val context: Context) {
    val runtimeDir: File = File(context.filesDir, "runtime")
    val glibcDir: File = File(runtimeDir, "glibc")
    val glibcLib: File = File(glibcDir, "lib")
    val loader: File = File(glibcLib, "ld-linux-aarch64.so.1")
    val engineDir: File = File(runtimeDir, "engine")
    val homeDir: File = File(runtimeDir, "home")
    val tmpDir: File = File(runtimeDir, "tmp")
    val binary: File = File(engineDir, "opencode")
    private val partFile: File = File(engineDir, ".download.part")
    private val tarball: File = File(engineDir, "cli.tgz")

    fun isGlibcReady(): Boolean = loader.isFile() && File(glibcLib, "libc.so.6").isFile()

    fun isBinaryReady(): Boolean = binary.isFile() && binary.canExecute()

    fun isMeteredNetwork(): Boolean {
        val cm = context.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
        val network = cm.activeNetwork ?: return false
        val caps = cm.getNetworkCapabilities(network) ?: return false
        return caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_METERED)
    }

    fun installGlibc(log: (String) -> Unit) {
        if (isGlibcReady()) {
            log("glibc runtime already present")
            return
        }
        log("Extracting bundled glibc runtime")
        glibcLib.mkdirs()
        File(glibcDir, "etc").mkdirs()
        val raw: InputStream = context.assets.open("glibc-min-arm64.tar.xz")
        val tar = TarArchiveInputStream(XZInputStream(raw))
        var extracted = 0
        while (true) {
            val entry = tar.nextTarEntry ?: break
            val name = entry.name.removePrefix("./").removePrefix("glibc/")
            if (name.isEmpty()) continue
            val dest = File(glibcDir, name)
            val destPath = dest.canonicalPath
            val rootPath = glibcDir.canonicalPath
            if (!destPath.startsWith(rootPath + File.separator)) {
                throw IllegalStateException("glibc entry escapes its folder: ${entry.name}")
            }
            if (entry.isDirectory) {
                dest.mkdirs()
            } else {
                dest.parentFile?.mkdirs()
                dest.outputStream().use { out -> tar.copyTo(out) }
                dest.setReadable(true, false)
                if (entry.name.contains("ld-linux")) {
                    dest.setExecutable(true, false)
                }
                extracted++
            }
        }
        tar.close()
        if (!isGlibcReady()) throw IllegalStateException("glibc extraction finished but the loader is missing")
        log("glibc runtime ready ($extracted files)")
    }

    fun download(onProgress: (downloaded: Long, total: Long) -> Unit, log: (String) -> Unit) {
        engineDir.mkdirs()
        if (isBinaryReady()) {
            log("OpenCode binary already present")
            return
        }
        var resumeFrom = if (partFile.isFile()) partFile.length() else 0L
        log("Downloading OpenCode $OPENCODE_VERSION (${formatMb(OPENCODE_SIZE)} MB) from the npm registry")
        val connection = (URL(OPENCODE_URL).openConnection() as HttpURLConnection).apply {
            connectTimeout = 30_000
            readTimeout = 60_000
            instanceFollowRedirects = true
            setRequestProperty("User-Agent", "REGEM/$OPENCODE_VERSION Android")
        }
        if (resumeFrom > 0) {
            connection.setRequestProperty("Range", "bytes=$resumeFrom-")
            log("Resuming download at ${formatMb(resumeFrom)} MB")
        }
        val code = connection.responseCode
        val append = code == HttpURLConnection.HTTP_PARTIAL && resumeFrom > 0
        if (code != HttpURLConnection.HTTP_OK && !append) {
            throw IllegalStateException("Download failed with HTTP $code")
        }
        if (!append) resumeFrom = 0L
        val total = if (append) {
            val rangeTotal = connection.getHeaderField("Content-Range")
                ?.substringAfterLast("/")?.toLongOrNull()
            rangeTotal ?: (resumeFrom + connection.contentLengthLong)
        } else {
            connection.contentLengthLong.takeIf { it > 0 } ?: OPENCODE_SIZE
        }
        val digest = MessageDigest.getInstance("SHA-512")
        if (append) {
            partFile.inputStream().use { input ->
                val buf = ByteArray(256 * 1024)
                while (true) {
                    val n = input.read(buf)
                    if (n <= 0) break
                    digest.update(buf, 0, n)
                }
            }
        }
        var downloaded = resumeFrom
        connection.inputStream.use { input ->
            val out = FileOutputStream(partFile, append)
            val buf = ByteArray(256 * 1024)
            var lastReport = 0L
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                digest.update(buf, 0, n)
                out.write(buf, 0, n)
                downloaded += n
                if (downloaded - lastReport >= 1024 * 1024) {
                    lastReport = downloaded
                    onProgress(downloaded, total)
                }
            }
            out.flush()
            out.close()
        }
        onProgress(downloaded, total)
        connection.disconnect()
        val got = "sha512-" + Base64.getEncoder().encodeToString(digest.digest())
        if (!verifyIntegrity(got, OPENCODE_INTEGRITY)) {
            partFile.delete()
            throw IllegalStateException(
                "Checksum mismatch. Expected $OPENCODE_INTEGRITY but got $got. The partial download was deleted."
            )
        }
        log("Checksum OK")
        if (tarball.exists()) tarball.delete()
        if (!partFile.renameTo(tarball)) {
            partFile.copyTo(tarball, overwrite = true)
            partFile.delete()
        }
    }

    fun installBinary(log: (String) -> Unit) {
        if (isBinaryReady()) {
            log("OpenCode binary already present")
            return
        }
        if (!tarball.isFile()) throw IllegalStateException("Downloaded package is missing. Run download again.")
        log("Extracting the OpenCode binary")
        engineDir.mkdirs()
        val tmp = File(engineDir, "opencode.new")
        var found = false
        tarball.inputStream().use { raw ->
            val tar = TarArchiveInputStream(GZIPInputStream(raw))
            while (true) {
                val entry = tar.nextTarEntry ?: break
                if (!isBinaryEntry(entry.name)) continue
                tmp.outputStream().use { out ->
                    val buf = ByteArray(256 * 1024)
                    var written = 0L
                    while (true) {
                        val n = tar.read(buf)
                        if (n <= 0) break
                        written += n
                        if (written > MAX_BINARY_BYTES) {
                            throw IllegalStateException("OpenCode binary in package is larger than 2 GB")
                        }
                        out.write(buf, 0, n)
                    }
                }
                found = true
                break
            }
            tar.close()
        }
        if (!found) throw IllegalStateException("The OpenCode package has no bin/opencode entry")
        tmp.setExecutable(true, false)
        tmp.setReadable(true, false)
        if (binary.exists()) binary.delete()
        if (!tmp.renameTo(binary)) {
            tmp.copyTo(binary, overwrite = true)
            tmp.delete()
        }
        binary.setExecutable(true, false)
        tarball.delete()
        log("OpenCode binary installed")
    }

    fun runVersion(log: (String) -> Unit): String {
        if (!isGlibcReady()) throw IllegalStateException("glibc runtime is missing. Run setup again.")
        if (!binary.isFile()) throw IllegalStateException("OpenCode binary is missing. Run setup again.")
        homeDir.mkdirs()
        tmpDir.mkdirs()
        log("Checking the engine version")
        val pb = ProcessBuilder(loader.absolutePath, "--library-path", glibcLib.absolutePath, binary.absolutePath, "--version")
        pb.environment().remove("LD_PRELOAD")
        pb.environment()["HOME"] = homeDir.absolutePath
        pb.environment()["TMPDIR"] = tmpDir.absolutePath
        pb.redirectErrorStream(true)
        val process = pb.start()
        val finished = process.waitFor(60, TimeUnit.SECONDS)
        if (!finished) {
            process.destroyForcibly()
            throw IllegalStateException("Version check timed out after 60 seconds")
        }
        val output = process.inputStream.readBytes().toString(Charsets.UTF_8).trim()
        if (process.exitValue() != 0 || output.isBlank()) {
            throw IllegalStateException("Version check failed (exit ${process.exitValue()}): $output")
        }
        log("Version output: $output")
        return output
    }

    companion object {
        const val OPENCODE_VERSION = "2.6.7"
        const val OPENCODE_URL =
            "https://registry.npmjs.org/@opencode/cli-linux-arm64/-/cli-linux-arm64-2.6.7.tgz"
        const val OPENCODE_INTEGRITY =
            "sha512-AorHS/AjYMOe28JI/EWBVpNLf7eQSMpU8sGf8rK8SENixtiKGtYxPRGdwPvNUVtyf+5tuVgiwmmOiZdiS4K1Ug=="
        // 126946683 bytes measured for this exact tarball on 2026-12-27.
        const val OPENCODE_SIZE: Long = 126_946_683L
        const val MAX_BINARY_BYTES: Long = 2L * 1024 * 1024 * 1024

        fun verifyIntegrity(got: String, want: String): Boolean = got == want

        fun isBinaryEntry(name: String): Boolean {
            val clean = name.removePrefix("./")
            return clean == "package/bin/opencode" || clean.endsWith("/bin/opencode")
        }

        fun formatMb(bytes: Long): String {
            val tenth = (bytes * 10 / (1024 * 1024))
            return "${tenth / 10}.${tenth % 10}"
        }

        fun formatSize(bytes: Long): String = "${formatMb(bytes)} MB"
    }
}
