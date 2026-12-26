package io.github.rhavans.regem

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class RuntimeInstallerTest {
    @Test
    fun integrityCheckMatchesPinnedValue() {
        assertTrue(RuntimeInstaller.verifyIntegrity(RuntimeInstaller.OPENCODE_INTEGRITY, RuntimeInstaller.OPENCODE_INTEGRITY))
        assertFalse(RuntimeInstaller.verifyIntegrity("sha512-bogus", RuntimeInstaller.OPENCODE_INTEGRITY))
    }

    @Test
    fun binaryEntryNames() {
        assertTrue(RuntimeInstaller.isBinaryEntry("package/bin/opencode"))
        assertTrue(RuntimeInstaller.isBinaryEntry("./package/bin/opencode"))
        assertFalse(RuntimeInstaller.isBinaryEntry("package/package.json"))
        assertFalse(RuntimeInstaller.isBinaryEntry("bin/other"))
    }

    @Test
    fun formatMbRoundsToOneDecimal() {
        assertEquals("121.0", RuntimeInstaller.formatMb(126_946_683L))
        assertEquals("0.0", RuntimeInstaller.formatMb(0L))
        assertEquals("1.5", RuntimeInstaller.formatMb(1_572_864L))
    }

    @Test
    fun pinnedSizeIsPositive() {
        assertTrue(RuntimeInstaller.OPENCODE_SIZE > 100_000_000L)
        assertTrue(RuntimeInstaller.OPENCODE_VERSION.isNotBlank())
    }
}
