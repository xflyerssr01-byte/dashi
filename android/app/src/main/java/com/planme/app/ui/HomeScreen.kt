package com.planme.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowForward
import androidx.compose.material.icons.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.withStyle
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

@Composable
fun HomeScreen(
    vm: PlanmeViewModel,
    ws: WorkspaceData,
    onOpenPlanner: (LocalDate) -> Unit,
    onOpenEditor: (String) -> Unit,
    onCreate: (ItemKind) -> Unit,
    onNewTask: () -> Unit,
    onSearch: () -> Unit,
    onViewAll: () -> Unit,
) {
    val today = LocalDate.now()
    var showRename by remember { mutableStateOf(false) }
    var pendingDeleteTask by remember { mutableStateOf<TaskItem?>(null) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 20.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        // ---- Header ----------------------------------------------------
        Row(verticalAlignment = Alignment.Top) {
            Column(modifier = Modifier.weight(1f)) {
                val dateLine = today
                    .format(DateTimeFormatter.ofPattern("EEEE · d MMMM yyyy", Locale.ENGLISH))
                    .uppercase(Locale.ENGLISH)
                Text(
                    text = dateLine,
                    fontSize = 10.sp,
                    fontWeight = FontWeight.Bold,
                    color = Muted,
                    letterSpacing = 1.4.sp,
                    fontFamily = ManropeFamily,
                )
                Spacer(Modifier.height(4.dp))
                val greeting = WorkspaceLogic.greetingForHour(
                    java.time.LocalTime.now().hour
                )
                Text(
                    text = buildAnnotatedString {
                        append("$greeting, ")
                        withStyle(
                            SpanStyle(
                                fontFamily = SerifItalicFamily,
                                color = GreenDark,
                            )
                        ) { append(ws.firstName()) }
                        append(".")
                    },
                    fontFamily = SerifFamily,
                    fontSize = 30.sp,
                    color = Ink,
                    maxLines = 2,
                )
            }
            IconButton(onClick = onSearch) {
                Icon(Icons.Filled.Search, contentDescription = "Search", tint = InkSoft)
            }
            Box(
                modifier = Modifier
                    .padding(top = 2.dp)
                    .size(42.dp)
                    .clip(CircleShape)
                    .background(HeroBg)
                    .clickable { showRename = true },
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = ws.firstName().take(1).uppercase(Locale.ENGLISH),
                    color = HeroText,
                    fontFamily = ManropeFamily,
                    fontWeight = FontWeight.Bold,
                    fontSize = 17.sp,
                )
            }
        }

        Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            var menuOpen by remember { mutableStateOf(false) }
            Box {
                Button(
                    onClick = { menuOpen = true },
                    colors = ButtonDefaults.buttonColors(containerColor = Green),
                    shape = RoundedCornerShape(14.dp),
                    contentPadding = PaddingValues(horizontal = 18.dp, vertical = 10.dp),
                ) {
                    Icon(Icons.Filled.Add, contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("New", fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
                }
                DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                    DropdownMenuItem(
                        text = { Text("New document") },
                        onClick = { menuOpen = false; onCreate(ItemKind.Doc) },
                    )
                    DropdownMenuItem(
                        text = { Text("New note") },
                        onClick = { menuOpen = false; onCreate(ItemKind.Note) },
                    )
                    DropdownMenuItem(
                        text = { Text("New task") },
                        onClick = { menuOpen = false; onNewTask() },
                    )
                }
            }
        }

        // ---- Momentum hero ----------------------------------------------
        MomentumCard(vm, ws, today, onOpenPlanner)

        // ---- Today's focus ----------------------------------------------
        PlanmeCard(modifier = Modifier.fillMaxWidth()) {
            val stat = WorkspaceLogic.dayStat(ws, today)
            val tasks = remember(ws.tasks, today) { WorkspaceLogic.tasksFor(ws, today) }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Today's focus", style = displayStyle(26))
                Spacer(Modifier.weight(1f))
                TextButton(onClick = { onOpenPlanner(today) }) {
                    Text("Open planner", color = GreenDark, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                    Spacer(Modifier.width(4.dp))
                    Icon(Icons.Filled.ArrowForward, null, tint = GreenDark, modifier = Modifier.size(15.dp))
                }
            }
            val subtitle = when {
                stat.planned == 0 -> "A blank page for today."
                stat.complete() -> "All ${stat.planned} ${if (stat.planned == 1) "task" else "tasks"} complete — today is green."
                else -> "${stat.done} of ${stat.planned} complete · ${stat.remaining()} left"
            }
            Text(
                text = subtitle,
                color = if (stat.complete()) GreenDark else Muted,
                fontSize = 12.5.sp,
                fontFamily = ManropeFamily,
            )
            Spacer(Modifier.height(10.dp))

            if (tasks.isEmpty()) {
                EmptyLeafState("Nothing planned for today.", "Add a small first step below.")
            } else {
                tasks.take(5).forEach { task ->
                    TaskRowView(
                        task = task,
                        onToggle = { vm.toggleTask(task.id) },
                        onDelete = { pendingDeleteTask = task },
                    )
                }
                if (tasks.size > 5) {
                    Text(
                        text = "+ ${tasks.size - 5} more in the planner",
                        fontSize = 11.sp,
                        color = Muted,
                        fontFamily = ManropeFamily,
                        modifier = Modifier.align(Alignment.End).padding(top = 4.dp),
                    )
                }
            }

            Spacer(Modifier.height(12.dp))
            QuickAddRow(
                onAdd = { title, category, priority ->
                    vm.addTask(title, today, category, priority)
                }
            )
        }

        // ---- Recent items -------------------------------------------------
        PlanmeCard(modifier = Modifier.fillMaxWidth()) {
            val recent = remember(ws.items) { ws.recentItems(3) }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Recent items", style = displayStyle(24))
                Spacer(Modifier.weight(1f))
                TextButton(onClick = onViewAll) {
                    Text("View all", color = GreenDark, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
                    Spacer(Modifier.width(4.dp))
                    Icon(Icons.Filled.ArrowForward, null, tint = GreenDark, modifier = Modifier.size(15.dp))
                }
            }
            Spacer(Modifier.height(6.dp))
            if (recent.isEmpty()) {
                Text(
                    text = "Nothing here yet. Capture your first thought below.",
                    color = Muted,
                    fontSize = 13.sp,
                    fontFamily = ManropeFamily,
                    modifier = Modifier.padding(vertical = 10.dp),
                )
            } else {
                recent.forEach { item ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .clickable { onOpenEditor(item.id) }
                            .padding(vertical = 9.dp, horizontal = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        KindTile(item.kind)
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = item.title.ifBlank { item.kind.defaultTitle },
                                fontFamily = ManropeFamily,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 14.5.sp,
                                color = Ink,
                                maxLines = 1,
                            )
                            Text(
                                text = "${kindNoun(item.kind)} · edited ${WorkspaceLogic.relativeTime(item.updatedAt)}",
                                fontSize = 11.5.sp,
                                color = Muted,
                                fontFamily = ManropeFamily,
                                maxLines = 1,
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

        // ---- Quick capture ------------------------------------------------
        PlanmeCard(modifier = Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Quick capture", style = displayStyle(22))
                Spacer(Modifier.weight(1f))
                Text("One click to start", color = Muted, fontSize = 11.5.sp, fontFamily = ManropeFamily)
            }
            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                for (kind in listOf(ItemKind.Doc, ItemKind.Note)) {
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(58.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(CardSoft)
                            .border(1.dp, kindAccent(kind).copy(alpha = 0.45f), RoundedCornerShape(14.dp))
                            .clickable { onCreate(kind) },
                        contentAlignment = Alignment.Center,
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            KindTile(kind, size = 28.dp)
                            Spacer(Modifier.width(7.dp))
                            Text(
                                kind.label,
                                fontFamily = ManropeFamily,
                                fontWeight = FontWeight.SemiBold,
                                fontSize = 13.sp,
                                color = Ink,
                            )
                        }
                    }
                }
            }
        }

        Spacer(Modifier.height(6.dp))
    }

    // ---- Rename ------------------------------------------------------------
    if (showRename) {
        var name by remember { mutableStateOf(ws.owner) }
        AlertDialog(
            onDismissRequest = { showRename = false },
            title = { Text("Your name", fontFamily = SerifFamily, fontSize = 22.sp) },
            text = {
                Column {
                    Text(
                        "Used for the greeting on Home. Stays on this device.",
                        fontSize = 13.sp,
                        color = Muted,
                        fontFamily = ManropeFamily,
                    )
                    Spacer(Modifier.height(12.dp))
                    OutlinedTextField(
                        value = name,
                        onValueChange = { name = it },
                        singleLine = true,
                        label = { Text("Name") },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        vm.setOwner(name)
                        showRename = false
                    }
                ) { Text("Save", color = GreenDark, fontWeight = FontWeight.SemiBold) }
            },
            dismissButton = {
                TextButton(onClick = { showRename = false }) { Text("Cancel") }
            },
            containerColor = CardBg,
        )
    }

    // ---- Delete-task confirmation ------------------------------------------
    pendingDeleteTask?.let { task ->
        AlertDialog(
            onDismissRequest = { pendingDeleteTask = null },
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
                        pendingDeleteTask = null
                    }
                ) { Text("Delete task", color = ClayInk, fontWeight = FontWeight.SemiBold) }
            },
            dismissButton = {
                TextButton(onClick = { pendingDeleteTask = null }) { Text("Cancel") }
            },
            containerColor = CardBg,
        )
    }
}

fun kindNoun(kind: ItemKind): String = when (kind) {
    ItemKind.Doc -> "Document"
    ItemKind.Note -> "Note"
    ItemKind.Script -> "Script"
}

@Composable
private fun QuickAddRow(
    onAdd: (String, Category, Priority) -> Unit,
) {
    var title by remember { mutableStateOf("") }
    var category by remember { mutableStateOf(Category.Work) }
    var priority by remember { mutableStateOf(Priority.Medium) }

    fun submit() {
        val clean = title.trim()
        if (clean.isNotEmpty()) {
            onAdd(clean, category, priority)
            title = ""
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedTextField(
                value = title,
                onValueChange = { title = it },
                modifier = Modifier.weight(1f).heightIn(min = 54.dp),
                placeholder = { Text("Add a task for today…", fontSize = 15.sp) },
                singleLine = true,
                shape = RoundedCornerShape(12.dp),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { submit() }),
                textStyle = LocalTextStyle.current.copy(fontFamily = ManropeFamily, fontSize = 15.sp),
            )
            Button(
                onClick = { submit() },
                colors = ButtonDefaults.buttonColors(containerColor = Green),
                shape = RoundedCornerShape(12.dp),
                modifier = Modifier.height(54.dp),
                contentPadding = PaddingValues(horizontal = 14.dp),
            ) {
                Icon(Icons.Filled.Add, null, Modifier.size(18.dp))
                Spacer(Modifier.width(4.dp))
                Text("Add", fontWeight = FontWeight.SemiBold, fontSize = 14.sp)
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            CycleChip(
                label = category.label,
                dotColor = categoryDot(category),
                soft = categorySoft(category),
                ink = categoryInk(category),
                onClick = { category = category.next() },
            )
            CycleChip(
                label = priority.label,
                dotColor = priorityDot(priority),
                soft = prioritySoft(priority),
                ink = priorityInk(priority),
                onClick = { priority = priority.next() },
            )
            Text("Tap to change", fontSize = 10.5.sp, color = Muted, fontFamily = ManropeFamily)
        }
    }
}

@Composable
fun CycleChip(label: String, dotColor: Color, soft: Color, ink: Color, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(12.dp))
            .background(soft)
            .clickable { onClick() }
            .padding(horizontal = 11.dp, vertical = 9.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(7.dp).clip(CircleShape).background(dotColor))
        Spacer(Modifier.width(6.dp))
        Text(label, color = ink, fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold, fontFamily = ManropeFamily)
    }
}

@Composable
private fun MomentumCard(
    vm: PlanmeViewModel,
    ws: WorkspaceData,
    today: LocalDate,
    onOpenPlanner: (LocalDate) -> Unit,
) {
    val stat = remember(ws, today) { WorkspaceLogic.dayStat(ws, today) }
    val complete = stat.complete()

    Surface(
        shape = RoundedCornerShape(26.dp),
        color = HeroBg,
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.padding(20.dp)) {
            TrackedEyebrow("CONSISTENCY, QUIETLY KEPT", color = GreenGlow, fontSize = 9)
            Spacer(Modifier.height(6.dp))
            Text("Momentum", fontFamily = SerifFamily, fontSize = 34.sp, color = HeroText)
            Text(
                text = "A square turns green only when every task for that day is done.",
                fontSize = 12.sp,
                color = HeroMuted,
                fontFamily = ManropeFamily,
            )
            Spacer(Modifier.height(16.dp))

            MomentumHeatmap(ws = ws, today = today, onDayTap = onOpenPlanner, weeks = 26)

            Spacer(Modifier.height(12.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Less", fontSize = 10.sp, color = HeroMuted, fontFamily = ManropeFamily)
                Spacer(Modifier.width(8.dp))
                for (n in 1..5) {
                    Box(
                        Modifier.size(10.dp).clip(RoundedCornerShape(3.dp)).background(greenShade(n))
                    )
                    Spacer(Modifier.width(4.dp))
                }
                Text("More", fontSize = 10.sp, color = HeroMuted, fontFamily = ManropeFamily)
                Spacer(Modifier.weight(1f))
                Text(
                    "Tap any day to open its plan",
                    fontSize = 10.sp,
                    color = HeroMuted,
                    fontFamily = ManropeFamily,
                    maxLines = 1,
                )
            }

            Spacer(Modifier.height(18.dp))

            // Today's progress panel (stacks under the grid on mobile).
            Surface(
                shape = RoundedCornerShape(20.dp),
                color = HeroPanel,
                border = androidx.compose.foundation.BorderStroke(1.dp, HeroPanelLine),
                modifier = Modifier.fillMaxWidth().clickable { onOpenPlanner(today) },
            ) {
                Column(modifier = Modifier.padding(18.dp)) {
                    Row {
                        TrackedEyebrow("TODAY'S PROGRESS", color = HeroMuted, fontSize = 8)
                        Spacer(Modifier.weight(1f))
                        val tag = "${today.dayOfWeek.name.take(3).uppercase(Locale.ENGLISH)} ${today.dayOfMonth}"
                        TrackedEyebrow(tag, color = GreenGlow, fontSize = 8)
                    }
                    Spacer(Modifier.height(10.dp))
                    Row(verticalAlignment = Alignment.Bottom) {
                        Text(
                            text = "${stat.done}",
                            fontFamily = SerifFamily,
                            fontSize = 42.sp,
                            color = HeroText,
                        )
                        Text(
                            text = " / ${stat.planned}",
                            fontFamily = SerifFamily,
                            fontSize = 26.sp,
                            color = HeroMuted,
                        )
                    }
                    Text(
                        if (stat.planned == 1) "task complete" else "tasks complete",
                        fontSize = 12.sp,
                        color = HeroMuted,
                        fontFamily = ManropeFamily,
                    )
                    Spacer(Modifier.height(10.dp))
                    ProgressTrack(
                        ratio = stat.ratio(),
                        trackColor = HeroPanelLine,
                        fillColor = if (complete) GreenGlow else GreenBright,
                    )
                    Spacer(Modifier.height(10.dp))
                    val (dotColor, status, statusColor) = when {
                        complete -> Triple(GreenGlow, "Today is green — every task done.", GreenGlow)
                        stat.planned == 0 -> Triple(HeroMuted, "No tasks planned for today yet.", HeroMuted)
                        stat.remaining() == 1 -> Triple(AmberBright, "1 task left to turn today green.", HeroText)
                        else -> Triple(
                            AmberBright,
                            "${stat.remaining()} tasks left to turn today green.",
                            HeroText,
                        )
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Box(Modifier.size(7.dp).clip(CircleShape).background(dotColor))
                        Spacer(Modifier.width(8.dp))
                        Text(status, fontSize = 12.sp, color = statusColor, fontFamily = ManropeFamily)
                    }

                    Spacer(Modifier.height(14.dp))
                    HorizontalDivider(color = HeroPanelLine)
                    Spacer(Modifier.height(14.dp))

                    val cur = WorkspaceLogic.currentStreak(ws, today)
                    val best = WorkspaceLogic.bestStreak(ws, today)
                    val rate = WorkspaceLogic.completionRate(ws, today, 30)
                    val allGreen = WorkspaceLogic.greenDaysTotal(ws, today)
                    fun dayLabel(n: Int) = if (n == 1) "$n day" else "$n days"
                    val stats = listOf(
                        "CURRENT STREAK" to dayLabel(cur),
                        "BEST STREAK" to dayLabel(best),
                        "30-DAY RATE" to "${(rate * 100).toInt()}%",
                        "GREEN DAYS" to "$allGreen",
                    )
                    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                        for (rowStart in 0..2 step 2) {
                            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                                for (i in rowStart until minOf(rowStart + 2, stats.size)) {
                                    Column(modifier = Modifier.weight(1f)) {
                                        TrackedEyebrow(stats[i].first, color = HeroMuted, fontSize = 8)
                                        Spacer(Modifier.height(3.dp))
                                        Text(
                                            stats[i].second,
                                            fontFamily = SerifFamily,
                                            fontSize = 24.sp,
                                            color = HeroText,
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
