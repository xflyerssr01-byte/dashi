package com.planme.app.widget

import android.content.Context
import android.content.Intent
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.glance.GlanceId
import androidx.glance.GlanceModifier
import androidx.glance.Image
import androidx.glance.ImageProvider
import androidx.glance.LocalSize
import androidx.glance.action.ActionParameters
import androidx.glance.appwidget.action.ActionCallback
import androidx.glance.appwidget.action.actionRunCallback
import androidx.glance.action.clickable
import androidx.glance.appwidget.GlanceAppWidget
import androidx.glance.appwidget.GlanceAppWidgetReceiver
import androidx.glance.appwidget.SizeMode
import androidx.glance.appwidget.provideContent
import androidx.glance.appwidget.updateAll
import androidx.glance.background
import androidx.glance.layout.Alignment
import androidx.glance.layout.Box
import androidx.glance.layout.Column
import androidx.glance.layout.Row
import androidx.glance.layout.Spacer
import androidx.glance.layout.fillMaxHeight
import androidx.glance.layout.fillMaxSize
import androidx.glance.layout.fillMaxWidth
import androidx.glance.layout.height
import androidx.glance.layout.padding
import androidx.glance.layout.size
import androidx.glance.layout.width
import androidx.glance.text.FontWeight
import androidx.glance.text.Text
import androidx.glance.text.TextAlign
import androidx.glance.text.TextStyle
import androidx.glance.unit.ColorProvider
import com.planme.app.MainActivity
import com.planme.app.R
import com.planme.app.model.WorkspaceLogic
import com.planme.app.model.WorkspaceStore
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

// Widget palette matches the GitHub dark contributions graph.
private val WidgetBg = Color(0xFF0D1117)
private val WidgetPanelLine = Color(0xFF2D333B)
private val WidgetText = Color(0xFFF0F6FC)
private val WidgetMuted = Color(0xFF8B949E)
private val WidgetGlow = Color(0xFF39D353)
private val WidgetGreen = Color(0xFF26A641)
private val WidgetAmber = Color(0xFFE3B34C)
private val WidgetEmpty = Color(0xFF2A3547)
private val WidgetFuture = Color(0xFF1B2432)
private val WidgetMissed = Color(0xFFC97B3D)
private val WidgetTodayCell = Color(0xFF986C30)

object WidgetUpdater {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    /** Re-render every Planme widget from the current workspace.json. */
    fun updateAll(context: Context) {
        val appContext = context.applicationContext
        scope.launch {
            runCatching { PlanmeWidget().updateAll(appContext) }
            runCatching { PlanmeSmallWidget().updateAll(appContext) }
        }
    }
}

private data class WidgetSnapshot(
    val done: Int,
    val planned: Int,
    val complete: Boolean,
    val streak: Int,
    val nextTitle: String?,
    val hasAnyTasksToday: Boolean,
)

private fun loadSnapshot(context: Context): WidgetSnapshot {
    val ws = WorkspaceStore(context).loadOrBlank()
    val today = LocalDate.now()
    val stat = WorkspaceLogic.dayStat(ws, today)
    val todayStr = today.toString()
    val next = ws.tasks.firstOrNull { it.due == todayStr && !it.done }?.title
    return WidgetSnapshot(
        done = stat.done,
        planned = stat.planned,
        complete = stat.complete(),
        streak = WorkspaceLogic.currentStreak(ws, today),
        nextTitle = next,
        hasAnyTasksToday = stat.planned > 0,
    )
}

private fun statusLine(snap: WidgetSnapshot): String = when {
    snap.complete -> "Today is green — every task done."
    !snap.hasAnyTasksToday -> "No tasks planned for today yet."
    snap.planned - snap.done == 1 -> "1 task left to turn today green."
    else -> "${snap.planned - snap.done} tasks left to turn today green."
}

private fun streakLine(snap: WidgetSnapshot): String = when {
    snap.streak == 0 -> "Start today"
    snap.streak == 1 -> "1 day streak"
    else -> "${snap.streak} day streak"
}

private fun openTodayIntent(context: Context): Intent =
    Intent(context, MainActivity::class.java).apply {
        putExtra("dest", "today")
        flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP
    }

/** Tap opens Planme on the Today/Planner screen. */
class OpenTodayAction : ActionCallback {
    override suspend fun onAction(
        context: Context,
        glanceId: GlanceId,
        parameters: ActionParameters,
    ) {
        context.startActivity(openTodayIntent(context))
    }
}

/** Grid widget (2x1): a compact GitHub-style mini grid ending today.
 *  No titles or branding inside the widget — just the day boxes, with
 *  today's count and streak as a tiny footer. */
class PlanmeWidget : GlanceAppWidget() {

    override val sizeMode: SizeMode = SizeMode.Exact

    override suspend fun provideGlance(context: Context, id: GlanceId) {
        val ws = WorkspaceStore(context).loadOrBlank()
        val snap = loadSnapshot(context)
        val today = LocalDate.now()

        provideContent {
            // Fixed mini geometry for a 2x1 widget: 20 week-columns of
            // 11dp steps with 9dp boxes and clear gaps between them.
            val weeks = 20
            val step = 11.dp
            val cell = 9.dp
            val todayMonday = today.minusDays((today.dayOfWeek.value - 1).toLong())
            val start = todayMonday.minusWeeks((weeks - 1).toLong())

            Box(
                modifier = GlanceModifier
                    .fillMaxSize()
                    .background(WidgetBg)
                    .clickable(actionRunCallback<OpenTodayAction>())
                    .padding(10.dp),
                contentAlignment = Alignment.Center,
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Row {
                        for (col in 0 until weeks) {
                            Column(modifier = GlanceModifier.width(step)) {
                                for (row in 0..6) {
                                    val date = start.plusDays((col * 7 + row).toLong())
                                    val future = date.isAfter(today)
                                    val stat = if (future) null else WorkspaceLogic.dayStat(ws, date)
                                    val complete = stat?.complete() == true
                                    val fill = when {
                                        future -> WidgetFuture
                                        stat == null || stat.planned == 0 -> WidgetEmpty
                                        complete -> widgetGreenShade(stat.planned)
                                        date == today -> WidgetTodayCell
                                        else -> WidgetMissed
                                    }
                                    Box(
                                        modifier = GlanceModifier.height(step).fillMaxWidth(),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        if (date == today && !complete) {
                                            Box(
                                                modifier = GlanceModifier
                                                    .size(cell)
                                                    .background(WidgetAmber),
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                Box(
                                                    modifier = GlanceModifier
                                                        .size(cell - 2.dp)
                                                        .background(fill),
                                                ) {}
                                            }
                                        } else {
                                            Box(
                                                modifier = GlanceModifier
                                                    .size(cell)
                                                    .background(fill),
                                            ) {}
                                        }
                                    }
                                }
                            }
                        }
                    }

                    Spacer(modifier = GlanceModifier.height(6.dp))

                    Row(modifier = GlanceModifier.fillMaxWidth()) {
                        Text(
                            text = "${snap.done}/${snap.planned} today",
                            style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 9.sp),
                        )
                        Spacer(modifier = GlanceModifier.defaultWeight())
                        Text(
                            text = streakLine(snap),
                            style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 9.sp),
                        )
                    }
                }
            }
        }
    }
}

private fun widgetGreenShade(planned: Int): Color = when {
    planned <= 1 -> Color(0xFF006D32)
    planned == 2 -> Color(0xFF26A641)
    planned == 3 -> Color(0xFF39D353)
    else -> Color(0xFF56D364)
}

/** Small widget (~2×2): brand, count, progress bar, streak. */
class PlanmeSmallWidget : GlanceAppWidget() {

    override val sizeMode: SizeMode = SizeMode.Exact

    override suspend fun provideGlance(context: Context, id: GlanceId) {
        val snap = loadSnapshot(context)
        val ratio = if (snap.planned == 0) 0f
        else snap.done.toFloat() / snap.planned.toFloat()

        provideContent {
            Box(
                modifier = GlanceModifier
                    .fillMaxSize()
                    .background(WidgetBg)
                    .clickable(actionRunCallback<OpenTodayAction>())
                    .padding(14.dp),
                contentAlignment = Alignment.Center,
            ) {
                Column(
                    modifier = GlanceModifier.fillMaxSize(),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Image(
                        provider = ImageProvider(R.mipmap.ic_launcher),
                        contentDescription = null,
                        modifier = GlanceModifier.size(30.dp),
                    )
                    Spacer(modifier = GlanceModifier.height(8.dp))
                    Text(
                        text = if (snap.complete) "Green" else "${snap.done}/${snap.planned}",
                        style = TextStyle(
                            color = ColorProvider(if (snap.complete) WidgetGlow else WidgetText),
                            fontSize = 26.sp,
                            fontWeight = FontWeight.Bold,
                            textAlign = TextAlign.Center,
                        ),
                    )
                    Spacer(modifier = GlanceModifier.height(8.dp))
                    val widgetWidth = LocalSize.current.width
                    Box(
                        modifier = GlanceModifier
                            .fillMaxWidth()
                            .height(7.dp)
                            .background(WidgetPanelLine),
                    ) {
                        if (ratio > 0f) {
                            val fillWidth = (widgetWidth - 28.dp) * ratio
                            Box(
                                modifier = GlanceModifier
                                    .width(fillWidth)
                                    .fillMaxHeight()
                                    .background(if (snap.complete) WidgetGlow else WidgetGreen),
                            ) {}
                        }
                    }
                    Spacer(modifier = GlanceModifier.height(8.dp))
                    Text(
                        text = streakLine(snap),
                        style = TextStyle(
                            color = ColorProvider(WidgetMuted),
                            fontSize = 11.sp,
                            textAlign = TextAlign.Center,
                        ),
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

class PlanmeWidgetReceiver : GlanceAppWidgetReceiver() {
    override val glanceAppWidget: GlanceAppWidget = PlanmeWidget()
}

class PlanmeSmallWidgetReceiver : GlanceAppWidgetReceiver() {
    override val glanceAppWidget: GlanceAppWidget = PlanmeSmallWidget()
}
