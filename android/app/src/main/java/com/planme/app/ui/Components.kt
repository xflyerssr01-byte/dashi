package com.planme.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.runtime.remember
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.planme.app.model.Category
import com.planme.app.model.ItemKind
import com.planme.app.model.Priority
import com.planme.app.model.TaskItem
import com.planme.app.model.WorkspaceData
import com.planme.app.model.WorkspaceLogic
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

// ---------------------------------------------------------------------------
// Kind / category / priority colours (mirror the desktop theme).
// ---------------------------------------------------------------------------

fun kindSoft(kind: ItemKind): Color = when (kind) {
    ItemKind.Doc -> BlueSoft
    ItemKind.Note -> ClaySoft
    ItemKind.Script -> VioletSoft
}

fun kindInk(kind: ItemKind): Color = when (kind) {
    ItemKind.Doc -> BlueInk
    ItemKind.Note -> ClayInk
    ItemKind.Script -> VioletInk
}

fun kindAccent(kind: ItemKind): Color = when (kind) {
    ItemKind.Doc -> Blue
    ItemKind.Note -> Clay
    ItemKind.Script -> Violet
}

fun categoryDot(category: Category): Color = when (category) {
    Category.Work -> Blue
    Category.Personal -> Clay
    Category.Learning -> Violet
    Category.Health -> Green
}

fun categorySoft(category: Category): Color = when (category) {
    Category.Work -> BlueSoft
    Category.Personal -> ClaySoft
    Category.Learning -> VioletSoft
    Category.Health -> GreenSoft
}

fun categoryInk(category: Category): Color = when (category) {
    Category.Work -> BlueInk
    Category.Personal -> ClayInk
    Category.Learning -> VioletInk
    Category.Health -> GreenDark
}

fun priorityDot(priority: Priority): Color = when (priority) {
    Priority.Low -> Green
    Priority.Medium -> Amber
    Priority.High -> Clay
}

fun priorityInk(priority: Priority): Color = when (priority) {
    Priority.Low -> GreenDark
    Priority.Medium -> AmberInk
    Priority.High -> ClayInk
}

fun prioritySoft(priority: Priority): Color = when (priority) {
    Priority.Low -> GreenSoft
    Priority.Medium -> AmberSoft
    Priority.High -> ClaySoft
}

// ---------------------------------------------------------------------------
// Small building blocks
// ---------------------------------------------------------------------------

@Composable
fun PlanmeCard(
    modifier: Modifier = Modifier,
    containerColor: Color = CardBg,
    content: @Composable ColumnScope.() -> Unit,
) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(22.dp),
        color = containerColor,
        border = androidx.compose.foundation.BorderStroke(1.dp, BorderColor),
        shadowElevation = 1.dp,
    ) {
        Column(modifier = Modifier.padding(20.dp), content = content)
    }
}

@Composable
fun TrackedEyebrow(text: String, color: Color = GreenDark, fontSize: Int = 10) {
    Text(
        text = text,
        fontFamily = ManropeFamily,
        fontWeight = FontWeight.Bold,
        fontSize = fontSize.sp,
        color = color,
        letterSpacing = 1.6.sp,
    )
}

@Composable
fun ProgressTrack(
    ratio: Float,
    trackColor: Color = CardSoft,
    fillColor: Color = GreenBright,
    height: androidx.compose.ui.unit.Dp = 7.dp,
    modifier: Modifier = Modifier,
) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(height)
            .clip(RoundedCornerShape(99.dp))
            .background(trackColor)
    ) {
        if (ratio > 0f) {
            Box(
                modifier = Modifier
                    .fillMaxHeight()
                    .fillMaxWidth(ratio.coerceIn(0f, 1f))
                    .clip(RoundedCornerShape(99.dp))
                    .background(fillColor)
            )
        }
    }
}

/** Small tile with a hand-drawn Doc/Note glyph or a "</>" code mark. */
@Composable
fun KindTile(kind: ItemKind, size: androidx.compose.ui.unit.Dp = 34.dp) {
    Box(
        modifier = Modifier
            .size(size)
            .clip(RoundedCornerShape(10.dp))
            .background(kindSoft(kind)),
        contentAlignment = Alignment.Center,
    ) {
        val ink = kindInk(kind)
        when (kind) {
            ItemKind.Script -> Text(
                text = "</>",
                fontFamily = MonoFamily,
                fontWeight = FontWeight.Bold,
                fontSize = 13.sp,
                color = ink,
            )
            else -> Canvas(modifier = Modifier.size(size * 0.58f)) {
                val stroke = 1.8.dp.toPx()
                val w = this.size.width
                val h = this.size.height
                if (kind == ItemKind.Doc) {
                    drawRoundRect(
                        color = ink,
                        topLeft = Offset(stroke, stroke),
                        size = Size(w - stroke * 2, h - stroke * 2),
                        cornerRadius = CornerRadius(4.dp.toPx(), 4.dp.toPx()),
                        style = Stroke(width = stroke),
                    )
                    // folded corner
                    val fold = w * 0.32f
                    drawLine(
                        ink,
                        Offset(w - stroke - fold, stroke),
                        Offset(w - stroke, stroke + fold),
                        strokeWidth = stroke,
                        cap = StrokeCap.Round,
                    )
                    // text lines
                    val lx = w * 0.28f
                    val rx = w * 0.72f
                    listOf(0.42f, 0.58f, 0.74f).forEachIndexed { idx, fy ->
                        drawLine(
                            ink,
                            Offset(lx, h * fy),
                            Offset(if (idx == 2) w * 0.6f else rx, h * fy),
                            strokeWidth = stroke,
                            cap = StrokeCap.Round,
                        )
                    }
                } else {
                    // Note: rounded rect, a pin square on top, two lines.
                    drawRoundRect(
                        color = ink,
                        topLeft = Offset(stroke, h * 0.16f),
                        size = Size(w - stroke * 2, h * 0.84f - stroke),
                        cornerRadius = CornerRadius(4.dp.toPx(), 4.dp.toPx()),
                        style = Stroke(width = stroke),
                    )
                    val pin = w * 0.3f
                    drawRect(
                        color = ink,
                        topLeft = Offset((w - pin) / 2, stroke * 0.4f),
                        size = Size(pin, h * 0.22f),
                    )
                    val lx = w * 0.28f
                    val rx = w * 0.72f
                    listOf(0.5f, 0.66f, 0.82f).forEachIndexed { idx, fy ->
                        drawLine(
                            ink,
                            Offset(lx, h * fy),
                            Offset(if (idx == 2) w * 0.58f else rx, h * fy),
                            strokeWidth = stroke,
                            cap = StrokeCap.Round,
                        )
                    }
                }
            }
        }
    }
}

/** Simple leaf outline, like the desktop mark's sprout. */
@Composable
fun LeafGlyph(color: Color = Green, size: androidx.compose.ui.unit.Dp = 22.dp) {
    Canvas(modifier = Modifier.size(size)) {
        val w = this.size.width
        val h = this.size.height
        val path = Path().apply {
            moveTo(w * 0.14f, h * 0.86f)
            cubicTo(w * 0.16f, h * 0.4f, w * 0.42f, h * 0.16f, w * 0.86f, h * 0.14f)
            cubicTo(w * 0.84f, h * 0.6f, w * 0.6f, h * 0.84f, w * 0.14f, h * 0.86f)
            close()
        }
        drawPath(path, color = color, style = Stroke(width = 1.9.dp.toPx(), cap = StrokeCap.Round))
        drawLine(
            color,
            Offset(w * 0.2f, h * 0.8f),
            Offset(w * 0.74f, h * 0.28f),
            strokeWidth = 1.6.dp.toPx(),
            cap = StrokeCap.Round,
        )
    }
}

@Composable
fun EmptyLeafState(title: String, subtitle: String) {
    Column(
        modifier = Modifier.fillMaxWidth().padding(vertical = 18.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(
            modifier = Modifier.size(52.dp).clip(CircleShape).background(GreenSoft),
            contentAlignment = Alignment.Center,
        ) {
            LeafGlyph(color = Green, size = 24.dp)
        }
        Spacer(Modifier.height(12.dp))
        Text(
            text = title,
            style = displayStyle(22),
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(4.dp))
        Text(
            text = subtitle,
            fontFamily = ManropeFamily,
            fontSize = 12.5.sp,
            color = Muted,
            textAlign = TextAlign.Center,
        )
    }
}

// ---------------------------------------------------------------------------
// Task row
// ---------------------------------------------------------------------------

@Composable
fun TaskRowView(
    task: TaskItem,
    onToggle: () -> Unit,
    onDelete: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .padding(horizontal = 8.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(
            modifier = Modifier
                .size(26.dp)
                .clip(CircleShape)
                .background(if (task.done) Green else Color.Transparent)
                .then(
                    if (task.done) Modifier
                    else Modifier.border(1.6.dp, Faint, CircleShape)
                )
                .clickable { onToggle() },
            contentAlignment = Alignment.Center,
        ) {
            if (task.done) {
                Icon(
                    imageVector = Icons.Filled.Check,
                    contentDescription = "Done",
                    tint = Color.White,
                    modifier = Modifier.size(15.dp),
                )
            }
        }
        Spacer(Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = task.title,
                fontFamily = ManropeFamily,
                fontWeight = if (task.done) FontWeight.Medium else FontWeight.SemiBold,
                fontSize = 15.sp,
                color = if (task.done) Muted else Ink,
                style = androidx.compose.ui.text.TextStyle(
                    textDecoration = if (task.done) TextDecoration.LineThrough else TextDecoration.None,
                    fontFamily = ManropeFamily,
                    fontSize = 15.sp,
                ),
                maxLines = 2,
            )
            Spacer(Modifier.height(3.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    Modifier.size(7.dp).clip(CircleShape).background(categoryDot(task.category))
                )
                Spacer(Modifier.width(5.dp))
                Text(task.category.label, fontSize = 11.sp, color = Muted, fontFamily = ManropeFamily)
                Spacer(Modifier.width(12.dp))
                Box(
                    Modifier.size(7.dp).clip(CircleShape).background(priorityDot(task.priority))
                )
                Spacer(Modifier.width(5.dp))
                Text(
                    task.priority.label,
                    fontSize = 11.sp,
                    color = priorityInk(task.priority),
                    fontFamily = ManropeFamily,
                )
            }
        }
        IconButton(onClick = onDelete, modifier = Modifier.size(38.dp)) {
            Icon(
                imageVector = Icons.Filled.Delete,
                contentDescription = "Delete task",
                tint = Muted,
                modifier = Modifier.size(19.dp),
            )
        }
    }
}

// ---------------------------------------------------------------------------
// Momentum heatmap (GitHub-style squares; green only when the day is done)
// ---------------------------------------------------------------------------

@Composable
fun MomentumHeatmap(
    ws: WorkspaceData,
    today: LocalDate,
    onDayTap: (LocalDate) -> Unit,
    weeks: Int = 40,
) {
    // Year grid: starts Jan 1 of the current year (first week column may
    // include a few blank late-December days) and runs to Dec 31, growing
    // day by day. Opens scrolled to the current week. Big GitHub-style
    // squares on white, scrolling sideways.
    val step = 26.dp
    val cell = 20.dp
    val corner = 5.dp
    val labelW = 32.dp
    val scroll = rememberScrollState()

    val yearStart = LocalDate.of(today.year, 1, 1)
    val startMonday = yearStart.minusDays((yearStart.dayOfWeek.value - 1).toLong())
    val dec31 = LocalDate.of(today.year, 12, 31)
    val endSunday = dec31.plusDays((7 - dec31.dayOfWeek.value).toLong())
    val totalWeeks = ((endSunday.toEpochDay() - startMonday.toEpochDay()) / 7 + 1).toInt()
    val todayCol = ((today.toEpochDay() - startMonday.toEpochDay()) / 7).toInt()
    val monthFmt = DateTimeFormatter.ofPattern("MMM", Locale.ENGLISH)

    Row(modifier = Modifier.fillMaxWidth()) {
        Column(modifier = Modifier.width(labelW)) {
            Spacer(Modifier.height(18.dp))
            for (row in 0..6) {
                Box(
                    modifier = Modifier.height(step).fillMaxWidth(),
                    contentAlignment = Alignment.CenterEnd,
                ) {
                    if (row == 0 || row == 2 || row == 4) {
                        Text(
                            text = if (row == 0) "Mon" else if (row == 2) "Wed" else "Fri",
                            fontSize = 10.sp,
                            color = Muted,
                            fontFamily = ManropeFamily,
                            modifier = Modifier.padding(end = 6.dp),
                        )
                    }
                }
            }
        }
        BoxWithConstraints(modifier = Modifier.weight(1f)) {
            val viewportW = maxWidth
            val density = LocalDensity.current
            LaunchedEffect(Unit) {
                val target = (step * todayCol - viewportW * 0.65f).coerceAtLeast(0.dp)
                scroll.scrollTo((target.value * density.density + 0.5f).toInt())
            }
            Row(modifier = Modifier.horizontalScroll(scroll)) {
                var prevMonth = -1
                for (col in 0 until totalWeeks) {
                    val monday = startMonday.plusDays((col * 7).toLong())
                    val showMonth = monday.year == today.year && monday.monthValue != prevMonth
                    prevMonth = monday.monthValue
                    Column(modifier = Modifier.width(step)) {
                        Box(
                            modifier = Modifier.height(18.dp).fillMaxWidth(),
                            contentAlignment = Alignment.BottomStart,
                        ) {
                            if (showMonth) {
                                Text(
                                    text = monday.format(monthFmt),
                                    fontSize = 10.sp,
                                    color = Muted,
                                    fontFamily = ManropeFamily,
                                )
                            }
                        }
                        for (row in 0..6) {
                            val date = startMonday.plusDays((col * 7 + row).toLong())
                            val preYear = date.year < today.year
                            val future = date.isAfter(today)
                            val stat = if (future || preYear) null else WorkspaceLogic.dayStat(ws, date)
                            val complete = stat?.complete() == true
                            val fill = when {
                                preYear -> Color(0xFFE6E9EC)
                                future -> Color.White
                                stat == null || stat.planned == 0 -> Color(0xFFE6E9EC)
                                complete -> gitGreen(stat.planned)
                                date == today -> Color(0xFFF2C14E)
                                else -> Color(0xFFE8A15C)
                            }
                            Box(
                                modifier = Modifier.size(step),
                                contentAlignment = Alignment.Center,
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(cell)
                                        .clip(RoundedCornerShape(corner))
                                        .background(fill)
                                        .then(
                                            when {
                                                future && !preYear -> Modifier.border(
                                                    1.dp, Color(0xFFD8DDE3), RoundedCornerShape(corner)
                                                )
                                                date == today && !complete -> Modifier.border(
                                                    2.dp, Color(0xFFB45309), RoundedCornerShape(corner)
                                                )
                                                else -> Modifier
                                            }
                                        )
                                        .clickable(enabled = !future && !preYear) { onDayTap(date) }
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

fun gitGreen(planned: Int): Color = when {
    planned <= 1 -> Color(0xFF9BE9A8)
    planned == 2 -> Color(0xFF40C463)
    planned == 3 -> Color(0xFF30A14E)
    else -> Color(0xFF216E39)
}


// ---------------------------------------------------------------------------
// Donut for "Day at a glance"
// ---------------------------------------------------------------------------

@Composable
fun ProgressDonut(done: Int, planned: Int, size: androidx.compose.ui.unit.Dp = 136.dp) {
    val ratio = if (planned == 0) 0f else done.toFloat() / planned.toFloat()
    Box(modifier = Modifier.size(size), contentAlignment = Alignment.Center) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val stroke = 13.dp.toPx()
            val inset = stroke / 2 + 1.dp.toPx()
            val arcSize = Size(this.size.width - inset * 2, this.size.height - inset * 2)
            drawArc(
                color = HeroPanelLine,
                startAngle = 0f,
                sweepAngle = 360f,
                useCenter = false,
                topLeft = Offset(inset, inset),
                size = arcSize,
                style = Stroke(width = stroke),
            )
            if (ratio > 0f) {
                drawArc(
                    color = GreenBright,
                    startAngle = -90f,
                    sweepAngle = 360f * ratio.coerceIn(0f, 1f),
                    useCenter = false,
                    topLeft = Offset(inset, inset),
                    size = arcSize,
                    style = Stroke(width = stroke, cap = StrokeCap.Round),
                )
            }
        }
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = "$done",
                fontFamily = SerifFamily,
                fontSize = 38.sp,
                color = HeroText,
            )
            Text(
                text = "of $planned done",
                fontSize = 11.5.sp,
                color = HeroMuted,
                fontFamily = ManropeFamily,
            )
        }
    }
}
