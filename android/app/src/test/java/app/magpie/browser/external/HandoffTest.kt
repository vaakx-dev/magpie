package app.magpie.browser.external

import org.junit.Assert.assertEquals
import org.junit.Test

class HandoffTest {
    private val spotify = ExternalApp("Spotify", "com.spotify.music")
    private val intentWithFallback = "intent://track/1#Intent;scheme=spotify;package=com.spotify.music;" +
        "S.browser_fallback_url=https%3A%2F%2Fopen.spotify.com%2Ftrack%2F1;end"
    private val intentWithoutFallback = "spotify:track:1"

    @Test
    fun opensAppsTheUserAskedFor() {
        assertEquals(Handoff.Open, handoff(Navigation(userGesture = true, typed = false)))
        assertEquals(Handoff.Open, handoff(Navigation(userGesture = false, typed = true)))
    }

    @Test
    fun confirmsAppsAPageOpensOnItsOwn() {
        assertEquals(Handoff.Confirm, handoff(Navigation(userGesture = false, typed = false)))
    }

    @Test
    fun promptsWithResolvedAppForBackgroundRedirectsWhenShown() {
        val action = decideHandoff(
            uri = intentWithoutFallback,
            navigation = Navigation(userGesture = false, typed = false),
            handler = spotify,
            shown = true,
        )
        assertEquals(HandoffAction.Confirm(PendingAppLink(intentWithoutFallback, spotify)), action)
    }

    @Test
    fun ignoresBackgroundRedirectsWhenTabIsHidden() {
        val action = decideHandoff(
            uri = intentWithoutFallback,
            navigation = Navigation(userGesture = false, typed = false),
            handler = spotify,
            shown = false,
        )
        assertEquals(HandoffAction.Ignore, action)
    }

    @Test
    fun fallsBackDirectlyWithoutPromptingWhenNoHandlerExists() {
        val autoRedirect = decideHandoff(
            uri = intentWithFallback,
            navigation = Navigation(userGesture = false, typed = false),
            handler = null,
            shown = true,
        )
        assertEquals(HandoffAction.Fallback("https://open.spotify.com/track/1"), autoRedirect)

        val userTap = decideHandoff(
            uri = intentWithFallback,
            navigation = Navigation(userGesture = true, typed = false),
            handler = null,
            shown = true,
        )
        assertEquals(HandoffAction.Fallback("https://open.spotify.com/track/1"), userTap)
    }

    @Test
    fun avoidsDeadPromptWhenNoHandlerAndNoFallback() {
        val autoRedirect = decideHandoff(
            uri = intentWithoutFallback,
            navigation = Navigation(userGesture = false, typed = false),
            handler = null,
            shown = true,
        )
        assertEquals(HandoffAction.Ignore, autoRedirect)

        val userTap = decideHandoff(
            uri = intentWithoutFallback,
            navigation = Navigation(userGesture = true, typed = false),
            handler = null,
            shown = true,
        )
        assertEquals(HandoffAction.Unavailable, userTap)
    }

    @Test
    fun opensDirectlyOnUserGestureWhenHandlerExists() {
        val action = decideHandoff(
            uri = intentWithoutFallback,
            navigation = Navigation(userGesture = true, typed = false),
            handler = spotify,
            shown = true,
        )
        assertEquals(HandoffAction.Open(intentWithoutFallback, spotify.packageName), action)
    }
}
