package com.dashi.app.ui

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
import com.dashi.app.model.ItemKind
import com.dashi.app.widget.WidgetUpdater
import java.time.LocalDate

sealed interface DashiScreen {
    data object Home : DashiScreen
    data object Planner : DashiScreen
    data class Library(val kind: ItemKind?) : DashiScreen
    data class Editor(val id: String, val returnTo: DashiScreen) : DashiScreen
}

@Composable
fun DashiApp(
    vm: DashiViewModel,
    dest: String?,
    onConsumeDest: () -> Unit,
) {
    val ws by vm.workspace.collectAsState()
    val context = LocalContext.current
    var screen by remember { mutableStateOf<DashiScreen>(DashiScreen.Home) }
    var plannerDate by remember { mutableStateOf(LocalDate.now()) }
    var focusTick by remember { mutableIntStateOf(0) }

    // Widget taps land here ("today" opens the Planner on today's date).
    LaunchedEffect(dest) {
        when (dest) {
            "today" -> {
                plannerDate = LocalDate.now()
                screen = DashiScreen.Planner
            }
            "home" -> screen = DashiScreen.Home
        }
        if (dest != null) onConsumeDest()
    }

    // Refresh widgets whenever the app comes to the front (new day rollover).
    LaunchedEffect(Unit) {
        WidgetUpdater.updateAll(context)
    }

    fun openPlanner(date: LocalDate) {
        plannerDate = date
        screen = DashiScreen.Planner
    }

    fun openEditor(id: String) {
        val back = (screen as? DashiScreen.Editor)?.returnTo ?: screen
        screen = DashiScreen.Editor(id, back)
    }

    fun create(kind: ItemKind) {
        val item = vm.createItem(kind)
        openEditor(item.id)
    }

    val current = screen
    BackHandler(enabled = current is DashiScreen.Editor) {
        screen = (current as DashiScreen.Editor).returnTo
    }

    Scaffold(
        containerColor = CreamBg,
        bottomBar = {
            if (current !is DashiScreen.Editor) {
                NavigationBar(containerColor = CardBg) {
                    val today = LocalDate.now()
                    NavItem(
                        label = "Home",
                        selected = current is DashiScreen.Home,
                        onClick = { screen = DashiScreen.Home },
                    ) {
                        Icon(Icons.Filled.Home, contentDescription = "Home", modifier = androidx.compose.ui.Modifier)
                    }
                    NavItem(
                        label = "Today",
                        selected = current is DashiScreen.Planner,
                        onClick = {
                            plannerDate = today
                            screen = DashiScreen.Planner
                        },
                    ) {
                        Icon(Icons.Filled.CheckCircle, contentDescription = "Today")
                    }
                    NavItem(
                        label = "Docs",
                        selected = current is DashiScreen.Library && current.kind == ItemKind.Doc,
                        onClick = { screen = DashiScreen.Library(ItemKind.Doc) },
                    ) {
                        Icon(Icons.Filled.List, contentDescription = "Documents")
                    }
                    NavItem(
                        label = "Notes",
                        selected = current is DashiScreen.Library && current.kind == ItemKind.Note,
                        onClick = { screen = DashiScreen.Library(ItemKind.Note) },
                    ) {
                        Icon(Icons.Filled.Edit, contentDescription = "Notes")
                    }
                    NavItem(
                        label = "Scripts",
                        selected = current is DashiScreen.Library && current.kind == ItemKind.Script,
                        onClick = { screen = DashiScreen.Library(ItemKind.Script) },
                    ) {
                        Text(
                            "</>",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 13.sp,
                            color = if (current is DashiScreen.Library &&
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
                DashiScreen.Home -> HomeScreen(
                    vm = vm,
                    ws = ws,
                    onOpenPlanner = { openPlanner(it) },
                    onOpenEditor = { openEditor(it) },
                    onCreate = { create(it) },
                    onNewTask = {
                        plannerDate = LocalDate.now()
                        focusTick++
                        screen = DashiScreen.Planner
                    },
                    onSearch = { screen = DashiScreen.Library(null) },
                    onViewAll = { screen = DashiScreen.Library(null) },
                )
                DashiScreen.Planner -> PlannerScreen(
                    vm = vm,
                    ws = ws,
                    date = plannerDate,
                    onDateChange = { plannerDate = it },
                    focusTick = focusTick,
                )
                is DashiScreen.Library -> LibraryScreen(
                    vm = vm,
                    ws = ws,
                    initialKind = s.kind,
                    onOpenEditor = { openEditor(it) },
                    onCreate = { create(it) },
                )
                is DashiScreen.Editor -> EditorScreen(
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
