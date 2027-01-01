package com.planme.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.KeyboardArrowLeft
import androidx.compose.material.icons.filled.KeyboardArrowRight
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.planme.app.model.Category
import com.planme.app.model.Priority
import com.planme.app.model.TaskItem
import com.planme.app.model.WorkspaceData
import com.planme.app.model.WorkspaceLogic
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

private val ritualQuotes = listOf(
    "Small days, stacked up, become a life." to "A green square is a kept promise.",
    "Slow is smooth, and smooth is green." to "One honest task at a time.",
    "Finish the thought; the day will follow." to "Planme daily ritual",
    "A page a day keeps the clutter away." to "Small steps, kept daily.",
    "Green is not a mood. It is a receipt." to "Done, checked, kept.",
    "Leave room to breathe — then begin." to "Today’s ritual",
    "The square turns when the last task does." to "Momentum, quietly kept.",
)

@Composable
fun PlannerScreen(
    vm: PlanmeViewModel,
    ws: WorkspaceData,
    date: LocalDate,
    onDateChange: (LocalDate) -> Unit,
    focusTick: Int,
) {
    val today = LocalDate.now()
    var title by remember { mutableStateOf("") }
    var category by remember { mutableStateOf(Category.Work) }
    var priority by remember { mutableStateOf(Priority.Medium) }
    var pendingDelete by remember { mutableStateOf<TaskItem?>(null) }
    val composerFocus = remember { FocusRequester() }

    LaunchedEffect(focusTick) {
        if (focusTick > 0) {
            runCatching { composerFocus.requestFocus() }
        }
    }

    fun submit() {
        val clean = title.trim()
        if (clean.isNotEmpty()) {
            vm.addTask(clean, date, category, priority)
            title = ""
            runCatching { composerFocus.requestFocus() }
        }
    }

    val stat = remember(ws, date) { WorkspaceLogic.dayStat(ws, date) }
    val tasks = remember(ws.tasks, date) { WorkspaceLogic.tasksFor(ws, date) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        // ---- Header -----------------------------------------------------
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(modifier = Modifier.weight(1f)) {
                val eyebrow = when {
                    date.isEqual(today) -> "TODAY'S PLAN"
                    date.isBefore(today) -> "LOOKING BACK"
                    else -> "PLANNING AHEAD"
                }
                TrackedEyebrow(eyebrow, color = GreenDark)
                Spacer(Modifier.height(4.dp))
                val titleText = date.format(
                    DateTimeFormatter.ofPattern("EEEE, d MMMM", Locale.ENGLISH)
                )
                Text(titleText, style = displayStyle(30), maxLines = 2)
                val diff = WorkspaceLogic.daysBetween(date, today)
                val rel = when {
                    diff == 0L -> "a fresh page for today"
                    diff > 0 -> "$diff days ago"
                    else -> "${-diff} days from now"
                }
                Text(
                    text = "${date.year} · $rel",
                    color = Muted,
                    fontSize = 12.sp,
                    fontFamily = ManropeFamily,
                )
            }
            Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                OutlinedIconButton(onClick = { onDateChange(date.minusDays(1)) }) {
                    Icon(Icons.Filled.KeyboardArrowLeft, contentDescription = "Previous day")
                }
                OutlinedButton(
                    onClick = { onDateChange(today) },
                    shape = RoundedCornerShape(12.dp),
                    contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                ) {
                    Text("Today", fontFamily = ManropeFamily, fontWeight = FontWeight.SemiBold, color = Ink)
                }
                OutlinedIconButton(onClick = { onDateChange(date.plusDays(1)) }) {
                    Icon(Icons.Filled.KeyboardArrowRight, contentDescription = "Next day")
                }
            }
        }

        // ---- Week strip ---------------------------------------------------
        val monday = date.minusDays((date.dayOfWeek.value - 1).toLong())
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            for (offset in 0..6) {
                val d = monday.plusDays(offset.toLong())
                val selected = d.isEqual(date)
                val isToday = d.isEqual(today)
                val s = WorkspaceLogic.dayStat(ws, d)
                val bg = when {
                    selected -> HeroBg
                    isToday -> GreenSoft
                    else -> CardBg
                }
                Column(
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(16.dp))
                        .background(bg)
                        .then(
                            if (selected) Modifier
                            else Modifier.border(1.dp, BorderColor, RoundedCornerShape(16.dp))
                        )
                        .clickable { onDateChange(d) }
                        .padding(vertical = 10.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        text = d.dayOfWeek.name.take(3).uppercase(Locale.ENGLISH),
                        fontSize = 9.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.2.sp,
                        color = if (selected) GreenGlow else if (isToday) GreenDark else Muted,
                        fontFamily = ManropeFamily,
                    )
                    Text(
                        text = "${d.dayOfMonth}",
                        fontFamily = SerifFamily,
                        fontSize = 22.sp,
                        color = if (selected) HeroText else if (isToday) Ink else InkSoft,
                    )
                    Spacer(Modifier.height(4.dp))
                    when {
                        s.planned > 0 && s.complete() -> Box(
                            Modifier.size(7.dp).clip(CircleShape).background(GreenBright)
                        )
                        s.planned > 0 -> Box(
                            Modifier.size(7.dp).clip(CircleShape).background(AmberBright)
                        )
                        else -> Box(
                            Modifier.size(7.dp).clip(CircleShape)
                                .border(1.2.dp, if (selected) HeroMuted else Faint, CircleShape)
                        )
                    }
                }
            }
        }

        // ---- Composer ------------------------------------------------------
        PlanmeCard(modifier = Modifier.fillMaxWidth()) {
            val composerLabel = if (date.isEqual(today)) {
                "ADD A TASK FOR TODAY"
            } else {
                "ADD A TASK · " + date.format(
                    DateTimeFormatter.ofPattern("EEE, d MMM", Locale.ENGLISH)
                ).uppercase(Locale.ENGLISH)
            }
            Row {
                TrackedEyebrow(composerLabel, color = GreenDark, fontSize = 9)
                Spacer(Modifier.weight(1f))
                Text(
                    date.dayOfWeek.name.lowercase(Locale.ENGLISH)
                        .replaceFirstChar { it.titlecase(Locale.ENGLISH) },
                    color = Muted,
                    fontSize = 11.5.sp,
                    fontFamily = ManropeFamily,
                )
            }
            Spacer(Modifier.height(10.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
                OutlinedTextField(
                    value = title,
                    onValueChange = { title = it },
                    modifier = Modifier.weight(1f).heightIn(min = 56.dp).focusRequester(composerFocus),
                    placeholder = { Text("What needs doing?", fontSize = 16.sp) },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                    keyboardActions = KeyboardActions(onDone = { submit() }),
                    textStyle = LocalTextStyle.current.copy(fontFamily = ManropeFamily, fontSize = 16.sp),
                )
                Button(
                    onClick = { submit() },
                    colors = ButtonDefaults.buttonColors(containerColor = Green),
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.height(56.dp),
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 0.dp),
                ) {
                    Icon(Icons.Filled.Add, null, Modifier.size(17.dp))
                    Spacer(Modifier.width(4.dp))
                    Text("Add", fontWeight = FontWeight.SemiBold)
                }
            }
            Spacer(Modifier.height(12.dp))
            Row(
                modifier = Modifier.horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for (c in Category.entries) {
                    val selected = c == category
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(12.dp))
                            .background(if (selected) categorySoft(c) else CardSoft)
                            .border(
                                1.dp,
                                if (selected) categoryDot(c).copy(alpha = 0.6f) else BorderColor,
                                RoundedCornerShape(12.dp),
                            )
                            .clickable { category = c }
                            .padding(horizontal = 12.dp, vertical = 8.dp),
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Box(Modifier.size(7.dp).clip(CircleShape).background(categoryDot(c)))
                            Spacer(Modifier.width(6.dp))
                            Text(
                                c.label,
                                fontSize = 12.5.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                                color = if (selected) categoryInk(c) else Muted,
                                fontFamily = ManropeFamily,
                            )
                        }
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for (p in Priority.entries) {
                    val selected = p == priority
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(12.dp))
                            .background(if (selected) prioritySoft(p) else CardSoft)
                            .border(
                                1.dp,
                                if (selected) priorityDot(p).copy(alpha = 0.6f) else BorderColor,
                                RoundedCornerShape(12.dp),
                            )
                            .clickable { priority = p }
                            .padding(horizontal = 12.dp, vertical = 8.dp),
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Box(Modifier.size(7.dp).clip(CircleShape).background(priorityDot(p)))
                            Spacer(Modifier.width(6.dp))
                            Text(
                                p.label,
                                fontSize = 12.5.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                                color = if (selected) priorityInk(p) else Muted,
                                fontFamily = ManropeFamily,
                            )
                        }
                    }
                }
            }
        }

        // ---- Tasks ----------------------------------------------------------
        PlanmeCard(modifier = Modifier.fillMaxWidth()) {
            val heading = if (date.isEqual(today)) {
                "Today's tasks"
            } else {
                "${date.dayOfWeek.name.lowercase(Locale.ENGLISH)
                    .replaceFirstChar { it.titlecase(Locale.ENGLISH) }}'s tasks"
            }
            Text(heading, style = displayStyle(24))
            Text(
                text = if (stat.planned == 0) "Nothing scheduled"
                else "${stat.done} of ${stat.planned} done · ${stat.remaining()} left",
                color = Muted,
                fontSize = 12.5.sp,
                fontFamily = ManropeFamily,
            )
            Spacer(Modifier.height(8.dp))
            if (tasks.isEmpty()) {
                EmptyLeafState("A quiet day, nothing planned.", "")
            } else {
                tasks.forEach { task ->
                    TaskRowView(
                        task = task,
                        onToggle = { vm.toggleTask(task.id) },
                        onDelete = { pendingDelete = task },
                    )
                }
            }
        }

        // ---- Day at a glance --------------------------------------------------
        Surface(
            shape = RoundedCornerShape(22.dp),
            color = HeroBg,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(modifier = Modifier.padding(20.dp)) {
                TrackedEyebrow("DAY AT A GLANCE", color = GreenGlow, fontSize = 9)
                Spacer(Modifier.height(16.dp))
                Box(modifier = Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                    ProgressDonut(done = stat.done, planned = stat.planned)
                }
                Spacer(Modifier.height(16.dp))
                val (headline, body) = when {
                    stat.complete() ->
                        "This day is green." to "Every planned task is done. Nothing more is owed."
                    stat.planned == 0 && date.isEqual(today) ->
                        "A blank page" to "Plans turn into green squares. Add one small task above."
                    stat.planned == 0 ->
                        "Still ahead" to "Add a few gentle tasks and let future-you thank you."
                    stat.remaining() == 1 ->
                        "1 to green." to "${stat.done} of ${stat.planned} tasks complete — one last step."
                    else ->
                        "${stat.remaining()} to green." to
                            "${stat.done} of ${stat.planned} tasks complete. Keep the next step small."
                }
                Text(headline, fontFamily = SerifFamily, fontSize = 24.sp, color = HeroText)
                Text(body, fontSize = 12.5.sp, color = HeroMuted, fontFamily = ManropeFamily)
                Spacer(Modifier.height(14.dp))
                Row {
                    GlanceStat("PLANNED", "${stat.planned}", Modifier.weight(1f))
                    GlanceStat("DONE", "${stat.done}", Modifier.weight(1f))
                    GlanceStat("LEFT", "${stat.remaining()}", Modifier.weight(1f))
                }
            }
        }

        // ---- Coming up ---------------------------------------------------------
        val upcoming = remember(ws.tasks, today) {
            ws.tasks
                .filter { !it.done && runCatching { LocalDate.parse(it.due) }.getOrNull()
                    ?.let { d -> d.isAfter(today) } == true }
                .sortedBy { it.due }
                .take(5)
        }
        PlanmeCard(modifier = Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Coming up", style = displayStyle(24))
                Spacer(Modifier.weight(1f))
                Text(
                    text = if (upcoming.isEmpty()) "clear runway"
                    else "${upcoming.size} open ahead",
                    color = Muted,
                    fontSize = 11.5.sp,
                    fontFamily = ManropeFamily,
                )
            }
            Spacer(Modifier.height(8.dp))
            if (upcoming.isEmpty()) {
                Text(
                    "Nothing scheduled ahead.",
                    color = Muted,
                    fontSize = 13.sp,
                    fontFamily = ManropeFamily,
                    modifier = Modifier.padding(vertical = 6.dp),
                )
            } else {
                upcoming.forEach { task ->
                    val due = runCatching { LocalDate.parse(task.due) }.getOrNull()
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .clickable(enabled = due != null) { due?.let(onDateChange) }
                            .padding(vertical = 8.dp, horizontal = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        val tomorrow = due?.isEqual(today.plusDays(1)) == true
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(9.dp))
                                .background(if (tomorrow) GreenSoft else AmberSoft)
                                .padding(horizontal = 10.dp, vertical = 6.dp),
                        ) {
                            Text(
                                text = if (tomorrow || due == null) "TMRW" else due.format(
                                    DateTimeFormatter.ofPattern("EEE d", Locale.ENGLISH)
                                ).uppercase(Locale.ENGLISH),
                                fontSize = 10.sp,
                                fontWeight = FontWeight.Bold,
                                color = if (tomorrow) GreenDark else AmberInk,
                                fontFamily = ManropeFamily,
                            )
                        }
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                task.title,
                                fontFamily = ManropeFamily,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 14.5.sp,
                                color = Ink,
                                maxLines = 1,
                            )
                            Text(
                                "${task.category.label} · ${task.priority.label}",
                                fontSize = 11.5.sp,
                                color = Muted,
                                fontFamily = ManropeFamily,
                            )
                        }
                        Icon(
                            Icons.Filled.KeyboardArrowRight,
                            contentDescription = null,
                            tint = Faint,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
            }
        }

        // ---- Ritual quote ---------------------------------------------------
        val quote = ritualQuotes[today.dayOfYear % ritualQuotes.size]
        Surface(
            shape = RoundedCornerShape(22.dp),
            color = HeroBg,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Box(
                modifier = Modifier.padding(20.dp),
                contentAlignment = Alignment.BottomEnd,
            ) {
                Column {
                    TrackedEyebrow("TODAY'S RITUAL", color = GreenGlow, fontSize = 9)
                    Spacer(Modifier.height(10.dp))
                    Text(
                        "“${quote.first}”",
                        fontFamily = SerifItalicFamily,
                        fontSize = 22.sp,
                        color = HeroText,
                    )
                    Spacer(Modifier.height(10.dp))
                    Text(quote.second, fontSize = 11.5.sp, color = HeroMuted, fontFamily = ManropeFamily)
                }
                LeafGlyph(
                    color = GreenBright.copy(alpha = 0.5f),
                    size = 54.dp,
                )
            }
        }

        Spacer(Modifier.height(6.dp))
    }

    pendingDelete?.let { task ->
        AlertDialog(
            onDismissRequest = { pendingDelete = null },
            title = { Text("Delete this task?", fontFamily = SerifFamily, fontSize = 22.sp) },
            text = {
                Text(
                    "“${task.title}” will be permanently removed. This can’t be undone.",
                    fontFamily = ManropeFamily,
                    fontSize = 14.sp,
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        vm.deleteTask(task.id)
                        pendingDelete = null
                    }
                ) { Text("Delete task", color = ClayInk, fontWeight = FontWeight.SemiBold) }
            },
            dismissButton = {
                TextButton(onClick = { pendingDelete = null }) { Text("Cancel") }
            },
            containerColor = CardBg,
        )
    }
}

@Composable
private fun GlanceStat(label: String, value: String, modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        TrackedEyebrow(label, color = HeroMuted, fontSize = 8)
        Spacer(Modifier.height(2.dp))
        Text(value, fontFamily = SerifFamily, fontSize = 20.sp, color = HeroText)
    }
}
