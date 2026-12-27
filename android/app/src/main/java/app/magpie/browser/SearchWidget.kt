package app.magpie.browser

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import app.magpie.browser.address.Incoming.Launch

class SearchWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) {
        val views = RemoteViews(context.packageName, R.layout.widget_search)
        views.setOnClickPendingIntent(R.id.search, context.search(Launch.Search))
        views.setOnClickPendingIntent(R.id.private_search, context.search(Launch.PrivateSearch))
        manager.updateAppWidget(ids, views)
    }

    private fun Context.search(launch: Launch): PendingIntent {
        val intent = Intent(this, MainActivity::class.java).setAction(launch.action)
        return PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_IMMUTABLE)
    }
}
