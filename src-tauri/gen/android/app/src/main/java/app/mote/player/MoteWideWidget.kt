package app.mote.player

import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.Context

class MoteWideWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        MoteWidgetManager.refreshWidgets(context, appWidgetIds, MoteWideWidget::class.java)
    }
}
