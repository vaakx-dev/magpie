package app.magpie.browser.permission

import app.magpie.browser.settings.MemoryPreferences
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.mozilla.geckoview.GeckoSession.PermissionDelegate
import org.mozilla.geckoview.GeckoSession.PermissionDelegate.ContentPermission

class RequestsTest {
    private val video = "https://video.example.com/watch"
    private val maps = "https://maps.example.com/"

    @Test
    fun allowsMutedAutoplaySilentlyWithoutPrompting() {
        val requests = Requests(Permissions(MemoryPreferences()))
        var decision: Int? = null
        val handled = requests.resolveContent(PermissionDelegate.PERMISSION_AUTOPLAY_INAUDIBLE, video) { decision = it }
        assertTrue(handled)
        assertEquals(ContentPermission.VALUE_ALLOW, decision)
        assertNull(requests.site)
    }

    @Test
    fun blocksAudibleAutoplaySilentlyWithoutPrompting() {
        for (memory in listOf(Permissions(MemoryPreferences()), null)) {
            val requests = Requests(memory)
            var decision: Int? = null
            val handled = requests.resolveContent(PermissionDelegate.PERMISSION_AUTOPLAY_AUDIBLE, video) { decision = it }
            assertTrue(handled)
            assertEquals(ContentPermission.VALUE_DENY, decision)
            assertNull(requests.site)
        }
    }

    @Test
    fun stillPromptsAndRemembersNonAutoplayContentPermissions() {
        val permissions = Permissions(MemoryPreferences())
        val requests = Requests(permissions)
        var first: Int? = null
        assertTrue(requests.resolveContent(PermissionDelegate.PERMISSION_GEOLOCATION, maps) { first = it })
        val prompt = requests.site
        assertNotNull(prompt)
        assertEquals(setOf(Kind.Location), prompt?.kinds)
        prompt?.remember(Decision.Allow)
        assertEquals(ContentPermission.VALUE_ALLOW, first)
        assertNull(requests.site)

        var second: Int? = null
        assertTrue(requests.resolveContent(PermissionDelegate.PERMISSION_GEOLOCATION, maps) { second = it })
        assertEquals(ContentPermission.VALUE_ALLOW, second)
        assertNull(requests.site)
    }

    @Test
    fun leavesUnsupportedContentPermissionsUnhandled() {
        val requests = Requests(Permissions(MemoryPreferences()))
        var decision: Int? = null
        assertFalse(requests.resolveContent(PermissionDelegate.PERMISSION_XR, video) { decision = it })
        assertNull(decision)
        assertNull(requests.site)
    }
}
