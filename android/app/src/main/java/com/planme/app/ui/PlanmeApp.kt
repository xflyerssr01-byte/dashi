package com.planme.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.List
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import com.planme.app.model.ItemKind
import com.planme.app.widget.WidgetUpdater
import java.time.LocalDate

sealed interface PlanmeScreen {
    data object Home : PlanmeScreen
    data object Planner : PlanmeScreen
    data class Library(val kind: ItemKind?) : PlanmeScreen
    data class Editor(val id: String, val returnTo: PlanmeScreen) : PlanmeScreen
}

@Composable
fun PlanmeApp(
    vm: PlanmeViewModel,
    dest: String?,
    onConsumeDest: () -> Unit,
) {
    val ws by vm.workspace.collectAsState()
    val context = LocalContext.current
    var screen by remember { mutableStateOf<PlanmeScreen>(PlanmeScreen.Home) }
    var plannerDate by remember { mutableStateOf(LocalDate.now()) }
    var focusTick by remember { mutableIntStateOf(0) }

    // Widget taps land here ("today" opens the Planner on today's date).
    LaunchedEffect(dest) {
        when (dest) {
            "today" -> {
                plannerDate = LocalDate.now()
                screen = PlanmeScreen.Planner
            }
            "home" -> screen = PlanmeScreen.Home
        }
        if (dest != null) onConsumeDest()
    }

    // Refresh widgets whenever the app comes to the front (new day rollover).
    LaunchedEffect(Unit) {
        WidgetUpdater.updateAll(context)
    }

    fun openPlanner(date: LocalDate) {
        plannerDate = date
        screen = PlanmeScreen.Planner
    }

    fun openEditor(id: String) {
        val back = (screen as? PlanmeScreen.Editor)?.returnTo ?: screen
        screen = PlanmeScreen.Editor(id, back)
    }

    fun create(kind: ItemKind) {
        val item = vm.createItem(kind)
        openEditor(item.id)
    }

    val current = screen
    BackHandler(enabled = current is PlanmeScreen.Editor) {
        screen = (current as PlanmeScreen.Editor).returnTo
    }

    Scaffold(
        containerColor = CreamBg,
        bottomBar = {
            if (current !is PlanmeScreen.Editor) {
                NavigationBar(containerColor = CardBg) {
                    val today = LocalDate.now()
                    NavItem(
                        label = "Home",
                        selected = current is PlanmeScreen.Home,
                        onClick = { screen = PlanmeScreen.Home },
                    ) {
                        Icon(Icons.Filled.Home, contentDescription = "Home", modifier = androidx.compose.ui.Modifier)
                    }
                    NavItem(
                        label = "Today",
                        selected = current is PlanmeScreen.Planner,
                        onClick = {
                            plannerDate = today
                            screen = PlanmeScreen.Planner
                        },
                    ) {
                        Icon(Icons.Filled.CheckCircle, contentDescription = "Today")
                    }
                    NavItem(
                        label = "Docs",
                        selected = current is PlanmeScreen.Library && current.kind == ItemKind.Doc,
                        onClick = { screen = PlanmeScreen.Library(ItemKind.Doc) },
                    ) {
                        Icon(Icons.Filled.List, contentDescription = "Documents")
                    }
                    NavItem(
                        label = "Notes",
                        selected = current is PlanmeScreen.Library && current.kind == ItemKind.Note,
                        onClick = { screen = PlanmeScreen.Library(ItemKind.Note) },
                    ) {
                        Icon(Icons.Filled.Edit, contentDescription = "Notes")
                    }
                    NavItem(
                        label = "Scripts",
                        selected = current is PlanmeScreen.Library && current.kind == ItemKind.Script,
                        onClick = { screen = PlanmeScreen.Library(ItemKind.Script) },
                    ) {
                        Text(
                            "</>",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 13.sp,
                            color = if (current is PlanmeScreen.Library &&
                                current.kind == ItemKind.Script
                            ) GreenDark else Muted,
                        )
                    }
                }
            }
        },
    ) { padding ->
        Box(
            modifier = Modifier
                .padding(padding)
                .fillMaxSize()
                .background(CreamBg),
        ) {
            when (val s = screen) {
                PlanmeScreen.Home -> HomeScreen(
                    vm = vm,
                    ws = ws,
                    onOpenPlanner = { openPlanner(it) },
                    onOpenEditor = { openEditor(it) },
                    onCreate = { create(it) },
                    onNewTask = {
                        plannerDate = LocalDate.now()
                        focusTick++
                        screen = PlanmeScreen.Planner
                    },
                    onSearch = { screen = PlanmeScreen.Library(null) },
                    onViewAll = { screen = PlanmeScreen.Library(null) },
                )
                PlanmeScreen.Planner -> PlannerScreen(
                    vm = vm,
                    ws = ws,
                    date = plannerDate,
                    onDateChange = { plannerDate = it },
                    focusTick = focusTick,
                )
                is PlanmeScreen.Library -> LibraryScreen(
                    vm = vm,
                    ws = ws,
                    initialKind = s.kind,
                    onOpenEditor = { openEditor(it) },
                    onCreate = { create(it) },
                )
                is PlanmeScreen.Editor -> EditorScreen(
                    vm = vm,
                    ws = ws,
                    itemId = s.id,
                    onBack = { screen = s.returnTo },
                    onDeleted = { screen = s.returnTo },
                )
            }
        }
    }
}

@Composable
private fun RowScope.NavItem(
    label: String,
    selected: Boolean,
    onClick: () -> Unit,
    icon: @Composable () -> Unit,
) {
    NavigationBarItem(
        selected = selected,
        onClick = onClick,
        icon = icon,
        label = {
            Text(
                label,
                fontSize = 11.sp,
                fontFamily = ManropeFamily,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
            )
        },
        colors = NavigationBarItemDefaults.colors(
            selectedIconColor = GreenDark,
            selectedTextColor = GreenDark,
            unselectedIconColor = Muted,
            unselectedTextColor = Muted,
            indicatorColor = GreenSoft,
        ),
    )
}
