package com.planme.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.Star
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.planme.app.model.Item
import com.planme.app.model.ItemKind
import com.planme.app.model.WorkspaceData
import com.planme.app.model.WorkspaceLogic
import java.util.Locale

private enum class LibSort(val label: String) {
    Recent("Recent"), Oldest("Oldest"), Title("Title A–Z")
}

@Composable
fun LibraryScreen(
    vm: PlanmeViewModel,
    ws: WorkspaceData,
    initialKind: ItemKind?,
    onOpenEditor: (String) -> Unit,
    onCreate: (ItemKind) -> Unit,
) {
    var kindFilter by remember(initialKind) { mutableStateOf<ItemKind?>(initialKind) }
    var query by remember { mutableStateOf("") }
    var favOnly by remember { mutableStateOf(false) }
    var tagFilter by remember { mutableStateOf<String?>(null) }
    var sort by remember { mutableStateOf(LibSort.Recent) }
    var deleteTarget by remember { mutableStateOf<Item?>(null) }

    val filtered = remember(ws.items, kindFilter, query, favOnly, tagFilter, sort) {
        val q = query.trim().lowercase(Locale.ENGLISH)
        var list = ws.items.filter { item ->
            (kindFilter == null || item.kind == kindFilter) &&
                (!favOnly || item.favorite) &&
                (tagFilter == null || item.tags.contains(tagFilter)) &&
                (q.isEmpty() ||
                    item.title.lowercase(Locale.ENGLISH).contains(q) ||
                    item.body.lowercase(Locale.ENGLISH).contains(q) ||
                    item.tags.any { it.lowercase(Locale.ENGLISH).contains(q) })
        }
        list = when (sort) {
            LibSort.Recent -> list.sortedByDescending { it.updatedMillis() }
            LibSort.Oldest -> list.sortedBy { it.updatedMillis() }
            LibSort.Title -> list.sortedBy { it.title.lowercase(Locale.ENGLISH) }
        }
        list
    }
    val isFiltered = query.isNotBlank() || favOnly || tagFilter != null
    val allTags = remember(ws.items) { ws.allTags() }

    val titleText = when (kindFilter) {
        ItemKind.Doc -> "Documents"
        ItemKind.Note -> "Notes"
        ItemKind.Script -> "Scripts"
        null -> "Everything"
    }
    val subtitleText = when (kindFilter) {
        ItemKind.Doc -> "Long-form docs, launch briefs, playbooks, and guides."
        ItemKind.Note -> "Quick thoughts, recaps, lists, and ideas worth keeping."
        ItemKind.Script -> "Runnable JavaScript, Python, and PowerShell — right beside your notes."
        null -> "Docs, notes, and scripts — one quiet shelf."
    }
    val searchHint = when (kindFilter) {
        ItemKind.Doc -> "Search documents…"
        ItemKind.Note -> "Search notes…"
        ItemKind.Script -> "Search scripts…"
        null -> "Search everything…"
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier.padding(horizontal = 20.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            TrackedEyebrow("LIBRARY", color = GreenDark)
            Row(verticalAlignment = Alignment.Top) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(titleText, style = displayStyle(34))
                    Text(subtitleText, color = Muted, fontSize = 13.sp, fontFamily = ManropeFamily)
                }
                var menuOpen by remember { mutableStateOf(false) }
                Box {
                    Button(
                        onClick = {
                            if (kindFilter != null) onCreate(kindFilter!!) else menuOpen = true
                        },
                        colors = ButtonDefaults.buttonColors(containerColor = Green),
                        shape = RoundedCornerShape(14.dp),
                        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 10.dp),
                    ) {
                        Icon(Icons.Filled.Add, null, Modifier.size(17.dp))
                        Spacer(Modifier.width(5.dp))
                        Text(
                            when (kindFilter) {
                                ItemKind.Doc -> "New doc"
                                ItemKind.Note -> "New note"
                                ItemKind.Script -> "New script"
                                null -> "New"
                            },
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 13.5.sp,
                        )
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
                            text = { Text("New script") },
                            onClick = { menuOpen = false; onCreate(ItemKind.Script) },
                        )
                    }
                }
            }

            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                modifier = Modifier.fillMaxWidth(),
                placeholder = { Text(searchHint, fontSize = 14.sp) },
                leadingIcon = { Icon(Icons.Filled.Search, contentDescription = "Search", tint = Muted) },
                singleLine = true,
                shape = RoundedCornerShape(16.dp),
                textStyle = LocalTextStyle.current.copy(fontFamily = ManropeFamily, fontSize = 14.sp),
                colors = OutlinedTextFieldDefaults.colors(
                    focusedContainerColor = CardBg,
                    unfocusedContainerColor = CardBg,
                ),
            )

            // Kind filter chips.
            Row(
                modifier = Modifier.horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                KindFilterChip("All", kindFilter == null) { kindFilter = null }
                for (kind in ItemKind.entries) {
                    KindFilterChip(kind.plural, kindFilter == kind) { kindFilter = kind }
                }
            }

            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    "${filtered.size} item${if (filtered.size == 1) "" else "s"}",
                    color = Muted,
                    fontSize = 12.5.sp,
                    fontFamily = ManropeFamily,
                )
                Spacer(Modifier.weight(1f))
                // Favorites toggle
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(12.dp))
                        .background(if (favOnly) AmberSoft else CardBg)
                        .border(
                            1.dp,
                            if (favOnly) Amber.copy(alpha = 0.7f) else BorderColor,
                            RoundedCornerShape(12.dp),
                        )
                        .clickable { favOnly = !favOnly }
                        .padding(horizontal = 12.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        if (favOnly) "★" else "☆",
                        fontSize = 15.sp,
                        color = if (favOnly) AmberInk else Muted,
                    )
                    Spacer(Modifier.width(6.dp))
                    Text(
                        "Favorites",
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = if (favOnly) AmberInk else InkSoft,
                        fontFamily = ManropeFamily,
                    )
                }
                Spacer(Modifier.width(8.dp))
                // Sort dropdown
                var sortOpen by remember { mutableStateOf(false) }
                Box {
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(12.dp))
                            .background(CardBg)
                            .border(1.dp, BorderColor, RoundedCornerShape(12.dp))
                            .clickable { sortOpen = true }
                            .padding(horizontal = 12.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text("Sort", fontSize = 11.sp, color = Muted, fontFamily = ManropeFamily)
                        Spacer(Modifier.width(6.dp))
                        Text(
                            sort.label,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = Ink,
                            fontFamily = ManropeFamily,
                        )
                        Icon(Icons.Filled.ArrowDropDown, null, tint = Muted, modifier = Modifier.size(18.dp))
                    }
                    DropdownMenu(expanded = sortOpen, onDismissRequest = { sortOpen = false }) {
                        for (s in LibSort.entries) {
                            DropdownMenuItem(
                                text = { Text(s.label) },
                                onClick = { sort = s; sortOpen = false },
                            )
                        }
                    }
                }
            }

            if (allTags.isNotEmpty()) {
                Row(
                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    TagChip("All tags", selected = tagFilter == null) { tagFilter = null }
                    for (tag in allTags) {
                        TagChip("#$tag", selected = tagFilter == tag) {
                            tagFilter = if (tagFilter == tag) null else tag
                        }
                    }
                }
            }
        }

        if (filtered.isEmpty()) {
            Box(
                modifier = Modifier.fillMaxSize().padding(horizontal = 20.dp),
                contentAlignment = Alignment.Center,
            ) {
                PlanmeCard(modifier = Modifier.fillMaxWidth()) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(vertical = 16.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        val emptyKind = kindFilter ?: ItemKind.Note
                        Box(
                            modifier = Modifier.size(56.dp).clip(CircleShape).background(kindSoft(emptyKind)),
                            contentAlignment = Alignment.Center,
                        ) {
                            KindTile(emptyKind, size = 34.dp)
                        }
                        Spacer(Modifier.height(14.dp))
                        if (isFiltered) {
                            Text("Nothing matches those filters.", style = displayStyle(22))
                            Spacer(Modifier.height(4.dp))
                            Text(
                                "Try a different search or tag.",
                                color = Muted,
                                fontSize = 13.sp,
                                fontFamily = ManropeFamily,
                            )
                            Spacer(Modifier.height(14.dp))
                            TextButton(onClick = {
                                query = ""
                                favOnly = false
                                tagFilter = null
                            }) {
                                Text("Clear filters", color = GreenDark, fontWeight = FontWeight.SemiBold)
                            }
                        } else {
                            Text("A quiet shelf, for now.", style = displayStyle(22))
                            Spacer(Modifier.height(4.dp))
                            Text(
                                "Create your first ${kindFilter?.let { singularLower(it) } ?: "item"} " +
                                    "and it will show up here, ready whenever you are.",
                                color = Muted,
                                fontSize = 13.sp,
                                fontFamily = ManropeFamily,
                            )
                            Spacer(Modifier.height(14.dp))
                            Button(
                                onClick = { onCreate(kindFilter ?: ItemKind.Doc) },
                                colors = ButtonDefaults.buttonColors(containerColor = Green),
                                shape = RoundedCornerShape(14.dp),
                            ) {
                                Icon(Icons.Filled.Add, null, Modifier.size(17.dp))
                                Spacer(Modifier.width(5.dp))
                                Text(
                                    "New ${kindFilter?.let { singularLower(it) } ?: "document"}",
                                    fontWeight = FontWeight.SemiBold,
                                )
                            }
                        }
                    }
                }
            }
        } else {
            LazyVerticalGrid(
                columns = GridCells.Adaptive(164.dp),
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(horizontal = 20.dp, vertical = 6.dp),
                horizontalArrangement = Arrangement.spacedBy(14.dp),
                verticalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                items(filtered, key = { it.id }) { item ->
                    ItemCard(
                        item = item,
                        onOpen = { onOpenEditor(item.id) },
                        onToggleFavorite = { vm.toggleFavorite(item.id) },
                        onDelete = { deleteTarget = item },
                    )
                }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Spacer(Modifier.height(18.dp))
                }
            }
        }
    }

    deleteTarget?.let { item ->
        AlertDialog(
            onDismissRequest = { deleteTarget = null },
            title = {
                Text(
                    "Delete this ${singularLower(item.kind)}?",
                    fontFamily = SerifFamily,
                    fontSize = 22.sp,
                )
            },
            text = {
                Text(
                    "“${item.title}” will be permanently removed from this workspace. This can’t be undone.",
                    fontFamily = ManropeFamily,
                    fontSize = 14.sp,
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        vm.deleteItem(item.id)
                        deleteTarget = null
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = ClayInk),
                    shape = RoundedCornerShape(12.dp),
                ) { Text("Delete forever") }
            },
            dismissButton = {
                TextButton(onClick = { deleteTarget = null }) { Text("Cancel") }
            },
            containerColor = CardBg,
        )
    }
}

@Composable
private fun KindFilterChip(label: String, selected: Boolean, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(12.dp))
            .background(if (selected) GreenSoft else CardBg)
            .border(
                1.dp,
                if (selected) Green.copy(alpha = 0.55f) else BorderColor,
                RoundedCornerShape(12.dp),
            )
            .clickable { onClick() }
            .padding(horizontal = 13.dp, vertical = 8.dp),
    ) {
        Text(
            label,
            fontSize = 12.5.sp,
            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
            color = if (selected) GreenDark else InkSoft,
            fontFamily = ManropeFamily,
        )
    }
}

@Composable
private fun TagChip(label: String, selected: Boolean, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .clip(RoundedCornerShape(10.dp))
            .background(if (selected) GreenSoft else CardBg)
            .border(
                1.dp,
                if (selected) Green.copy(alpha = 0.55f) else BorderColor,
                RoundedCornerShape(10.dp),
            )
            .clickable { onClick() }
            .padding(horizontal = 11.dp, vertical = 7.dp),
    ) {
        Text(
            label,
            fontSize = 12.sp,
            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
            color = if (selected) GreenDark else InkSoft,
            fontFamily = ManropeFamily,
        )
    }
}

@Composable
private fun ItemCard(
    item: Item,
    onOpen: () -> Unit,
    onToggleFavorite: () -> Unit,
    onDelete: () -> Unit,
) {
    Surface(
        shape = RoundedCornerShape(20.dp),
        color = CardBg,
        border = androidx.compose.foundation.BorderStroke(1.dp, BorderColor),
        shadowElevation = 1.dp,
        modifier = Modifier.fillMaxWidth().clickable { onOpen() },
    ) {
        Column(
            modifier = Modifier.padding(16.dp).heightIn(min = 168.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                KindTile(item.kind, size = 32.dp)
                Spacer(Modifier.width(9.dp))
                Column {
                    Text(
                        when (item.kind) {
                            ItemKind.Doc -> "DOCUMENT"
                            ItemKind.Note -> "NOTE"
                            ItemKind.Script -> "SCRIPT"
                        },
                        fontSize = 9.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.2.sp,
                        color = kindInk(item.kind),
                        fontFamily = ManropeFamily,
                    )
                    if (item.kind == ItemKind.Script) {
                        Text(
                            item.effectiveLang().label.uppercase(Locale.ENGLISH),
                            fontSize = 8.sp,
                            color = Muted,
                            fontFamily = ManropeFamily,
                        )
                    }
                }
                Spacer(Modifier.weight(1f))
                IconButton(onClick = onToggleFavorite, modifier = Modifier.size(32.dp)) {
                    Text(
                        if (item.favorite) "★" else "☆",
                        fontSize = 19.sp,
                        color = if (item.favorite) Amber else Faint,
                    )
                }
                IconButton(onClick = onDelete, modifier = Modifier.size(32.dp)) {
                    Icon(
                        Icons.Filled.Delete,
                        contentDescription = "Delete",
                        tint = Muted,
                        modifier = Modifier.size(18.dp),
                    )
                }
            }

            Text(
                text = item.title.ifBlank { item.kind.defaultTitle },
                fontFamily = SerifFamily,
                fontSize = 20.sp,
                color = Ink,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )

            val excerptText = cardExcerpt(item)
            Text(
                text = excerptText,
                fontFamily = if (item.kind == ItemKind.Script) MonoFamily else ManropeFamily,
                fontSize = if (item.kind == ItemKind.Script) 11.sp else 12.5.sp,
                color = InkSoft,
                maxLines = 3,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f, fill = false),
            )

            if (item.tags.isNotEmpty()) {
                Row(
                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    for (tag in item.tags.take(3)) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(8.dp))
                                .background(kindSoft(item.kind))
                                .padding(horizontal = 8.dp, vertical = 4.dp),
                        ) {
                            Text(
                                "#$tag",
                                fontSize = 10.5.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = kindInk(item.kind),
                                fontFamily = ManropeFamily,
                            )
                        }
                    }
                }
            }

            val meta = if (item.kind == ItemKind.Script) {
                "${item.effectiveLang().label} · ${WorkspaceLogic.relativeTime(item.updatedAt)}"
            } else {
                val words = WorkspaceLogic.wordCount(item.body)
                "$words words · ${WorkspaceLogic.relativeTime(item.updatedAt)}"
            }
            Text(
                text = meta,
                fontSize = 10.5.sp,
                color = Muted,
                fontFamily = ManropeFamily,
                modifier = Modifier.align(Alignment.End),
            )
        }
    }
}

private fun cardExcerpt(item: Item): String {
    if (item.kind == ItemKind.Script) {
        val flat = item.body.trim().replace(Regex("\\s+"), " ")
        return if (flat.length <= 120) flat else flat.take(120).trimEnd() + " …"
    }
    val stripped = WorkspaceLogic.stripMarkdown(item.body)
    return if (stripped.isEmpty()) "Nothing written yet — open to start."
    else WorkspaceLogic.excerpt(item.body, 120)
}

fun singularLower(kind: ItemKind): String = when (kind) {
    ItemKind.Doc -> "doc"
    ItemKind.Note -> "note"
    ItemKind.Script -> "script"
}
