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

// Widget palette matches the app's forest-green hero.
private val WidgetBg = Color(0xFF14271F)
private val WidgetPanelLine = Color(0xFF2E4A3C)
private val WidgetText = Color(0xFFF4F0E7)
private val WidgetMuted = Color(0xFF9DB3A6)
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

/** Medium widget (~4×2): brand, big count, status, progress bar, next task. */
class PlanmeWidget : GlanceAppWidget() {

    override val sizeMode: SizeMode = SizeMode.Exact

    override suspend fun provideGlance(context: Context, id: GlanceId) {
        val snap = loadSnapshot(context)
        val ratio = if (snap.planned == 0) 0f
        else snap.done.toFloat() / snap.planned.toFloat()
        val statusColor = if (snap.complete) WidgetGlow else WidgetText

        provideContent {
            Box(
                modifier = GlanceModifier
                    .fillMaxSize()
                    .background(WidgetBg)
                    .clickable(actionRunCallback<OpenTodayAction>())
                    .padding(16.dp),
            ) {
                Column(modifier = GlanceModifier.fillMaxSize()) {
                    Row(
                        modifier = GlanceModifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Image(
                            provider = ImageProvider(R.mipmap.ic_launcher),
                            contentDescription = null,
                            modifier = GlanceModifier.size(26.dp),
                        )
                        Spacer(modifier = GlanceModifier.width(8.dp))
                        Text(
                            text = "PLANME",
                            style = TextStyle(
                                color = ColorProvider(WidgetGlow),
                                fontSize = 11.sp,
                                fontWeight = FontWeight.Bold,
                            ),
                        )
                        Spacer(modifier = GlanceModifier.defaultWeight())
                        Text(
                            text = streakLine(snap),
                            style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 11.sp),
                        )
                    }

                    Spacer(modifier = GlanceModifier.height(12.dp))

                    Row(
                        modifier = GlanceModifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "${snap.done}/${snap.planned}",
                            style = TextStyle(
                                color = ColorProvider(WidgetText),
                                fontSize = 34.sp,
                                fontWeight = FontWeight.Bold,
                            ),
                        )
                        Spacer(modifier = GlanceModifier.width(14.dp))
                        Column {
                            Text(
                                text = if (snap.planned == 1) "task complete" else "tasks complete",
                                style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 12.sp),
                            )
                            Text(
                                text = statusLine(snap),
                                style = TextStyle(
                                    color = ColorProvider(statusColor),
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Medium,
                                ),
                                maxLines = 2,
                            )
                        }
                    }

                    Spacer(modifier = GlanceModifier.height(12.dp))

                    // Progress bar (track + filled fraction, sized to widget).
                    val widgetWidth = LocalSize.current.width
                    Box(
                        modifier = GlanceModifier
                            .fillMaxWidth()
                            .height(8.dp)
                            .background(WidgetPanelLine),
                    ) {
                        if (ratio > 0f) {
                            val fillWidth = (widgetWidth - 32.dp) * ratio
                            Box(
                                modifier = GlanceModifier
                                    .width(fillWidth)
                                    .fillMaxHeight()
                                    .background(if (snap.complete) WidgetGlow else WidgetGreen),
                            ) {}
                        }
                    }

                    Spacer(modifier = GlanceModifier.height(10.dp))

                    Text(
                        text = when {
                            snap.complete -> "Every task done — lovely work today."
                            snap.nextTitle != null -> "Next: ${snap.nextTitle}"
                            snap.hasAnyTasksToday -> "Tap to open today in Planme."
                            else -> "Tap to plan today in Planme."
                        },
                        style = TextStyle(color = ColorProvider(WidgetMuted), fontSize = 12.sp),
                        maxLines = 1,
                    )
                }
            }
        }
    }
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
