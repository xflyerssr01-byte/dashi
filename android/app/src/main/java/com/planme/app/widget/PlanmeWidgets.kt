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

// Widget palette matches the desktop Momentum panel (XP Luna blue).
private val WidgetBg = Color(0xFF0F4BD8)
private val WidgetPanelLine = Color(0xFF6FA0F5)
private val WidgetText = Color(0xFFFFFFFF)
private val WidgetMuted = Color(0xFFBFD6FF)
private val WidgetEmpty = Color(0xFF1B3F88)
private val WidgetFuture = Color(0xFF27549E)
private val WidgetMissed = Color(0xFF9C6B30)
private val WidgetTodayCell = Color(0xFF986C30)
private val WidgetGlow = Color(0xFF8EE3AE)
private val WidgetGreen = Color(0xFF4CD18A)
private val WidgetAmber = Color(0xFFE3B34C)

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

/** Large widget (~4x3): the full Momentum heatmap grid so every day box is
 *  visible on the home screen, ending on the current week (today ringed). */
class PlanmeWidget : GlanceAppWidget() {

    override val sizeMode: SizeMode = SizeMode.Exact

    override suspend fun provideGlance(context: Context, id: GlanceId) {
        val ws = WorkspaceStore(context).loadOrBlank()
        val snap = loadSnapshot(context)
        val today = LocalDate.now()

        provideContent {
            val size = LocalSize.current
            // Leave room for padding (14dp x2) and the weekday-label column.
            val weeks = ((size.width - 52.dp) / 13.dp).toInt().coerceIn(14, 26)
            val availW = size.width - 28.dp - 24.dp
            val step = availW / weeks
            val cell = step * 0.78f
            val todayMonday = today.minusDays((today.dayOfWeek.value - 1).toLong())
            val start = todayMonday.minusWeeks((weeks - 1).toLong())
            val monthFmt = DateTimeFormatter.ofPattern("MMM", Locale.ENGLISH)

            Box(
                modifier = GlanceModifier
                    .fillMaxSize()
                    .background(WidgetBg)
                    .clickable(actionRunCallback<OpenTodayAction>())
                    .padding(14.dp),
            ) {
                Column(modifier = GlanceModifier.fillMaxSize()) {
                    // Header: brand + streak.
                    Row(
                        modifier = GlanceModifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Image(
                            provider = ImageProvider(R.mipmap.ic_launcher),
                            contentDescription = null,
                            modifier = GlanceModifier.size(24.dp),
                        )
                        Spacer(modifier = GlanceModifier.width(8.dp))
                        Text(
                            text = "Momentum",
                            style = TextStyle(
                                color = ColorProvider(WidgetText),
                                fontSize = 16.sp,
                                fontWeight = FontWeight.Bold,
                            ),
                        )
                        Spacer(modifier = GlanceModifier.defaultWeight())
                        Text(
                            text = streakLine(snap),
                            style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 11.sp),
                        )
                    }

                    Spacer(modifier = GlanceModifier.height(10.dp))

                    // Heatmap grid: rows Mon-Sun, columns = weeks ending today.
                    Row(modifier = GlanceModifier.fillMaxWidth()) {
                        Column(modifier = GlanceModifier.width(24.dp)) {
                            Spacer(modifier = GlanceModifier.height(12.dp))
                            for (row in 0..6) {
                                Box(
                                    modifier = GlanceModifier.height(step).fillMaxWidth(),
                                    contentAlignment = Alignment.CenterEnd,
                                ) {
                                    if (row == 0 || row == 2 || row == 4) {
                                        Text(
                                            text = if (row == 0) "Mon" else if (row == 2) "Wed" else "Fri",
                                            style = TextStyle(
                                                color = ColorProvider(WidgetMuted),
                                                fontSize = 8.sp,
                                            ),
                                            modifier = GlanceModifier.padding(end = 4.dp),
                                        )
                                    }
                                }
                            }
                        }
                        Row {
                            var prevMonth = -1
                            for (col in 0 until weeks) {
                                val monday = start.plusDays((col * 7).toLong())
                                val monthValue = monday.monthValue
                                val showMonth = monthValue != prevMonth
                                prevMonth = monthValue
                                Column(modifier = GlanceModifier.width(step)) {
                                    Box(
                                        modifier = GlanceModifier.height(12.dp).fillMaxWidth(),
                                    ) {
                                        if (showMonth) {
                                            Text(
                                                text = monday.format(monthFmt),
                                                style = TextStyle(
                                                    color = ColorProvider(WidgetMuted),
                                                    fontSize = 8.sp,
                                                ),
                                            )
                                        }
                                    }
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
                                                // Gold ring around today's cell.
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
                    }

                    Spacer(modifier = GlanceModifier.height(8.dp))

                    // Footer: legend + today's status.
                    Row(
                        modifier = GlanceModifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "Less",
                            style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 9.sp),
                        )
                        Spacer(modifier = GlanceModifier.width(6.dp))
                        for (n in 1..5) {
                            Box(
                                modifier = GlanceModifier
                                    .size(8.dp)
                                    .background(widgetGreenShade(n)),
                            ) {}
                            Spacer(modifier = GlanceModifier.width(3.dp))
                        }
                        Text(
                            text = "More",
                            style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 9.sp),
                        )
                        Spacer(modifier = GlanceModifier.defaultWeight())
                        Text(
                            text = "${snap.done}/${snap.planned} · ${statusLine(snap)}",
                            style = TextStyle(
                                color = ColorProvider(if (snap.complete) WidgetGlow else WidgetText),
                                fontSize = 10.sp,
                                fontWeight = FontWeight.Medium,
                            ),
                            maxLines = 1,
                        )
                    }

                    Spacer(modifier = GlanceModifier.height(4.dp))

                    Text(
                        text = when {
                            snap.complete -> "Every task done — lovely work today."
                            snap.nextTitle != null -> "Next: ${snap.nextTitle}"
                            snap.hasAnyTasksToday -> "Tap to open today in Planme."
                            else -> "Tap to plan today in Planme."
                        },
                        style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 10.sp),
                        maxLines = 1,
                    )
                }
            }
        }
    }
}

private fun widgetGreenShade(planned: Int): Color = when {
    planned <= 1 -> Color(0xFF1F7953)
    planned == 2 -> Color(0xFF269261)
    planned == 3 -> Color(0xFF31AD73)
    planned == 4 -> Color(0xFF48CA89)
    else -> Color(0xFF77E3A6)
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
                        text = "PLANME",
                        style = TextStyle(
                            color = ColorProvider(WidgetGlow),
                            fontSize = 10.sp,
                            fontWeight = FontWeight.Bold,
                        ),
                    )
                    Spacer(modifier = GlanceModifier.height(6.dp))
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
