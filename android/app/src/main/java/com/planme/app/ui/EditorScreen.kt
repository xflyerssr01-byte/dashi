package com.planme.app.ui

import android.widget.Toast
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
import androidx.compose.material.icons.filled.ArrowBack
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Share
import androidx.compose.material.icons.filled.Star
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.*
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.OffsetMapping
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.input.TransformedText
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.planme.app.model.ItemKind
import com.planme.app.model.ScriptLang
import com.planme.app.model.WorkspaceData
import com.planme.app.model.WorkspaceLogic
import com.planme.app.model.parseOffsetMillis
import java.io.File
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

@Composable
fun EditorScreen(
    vm: PlanmeViewModel,
    ws: WorkspaceData,
    itemId: String,
    onBack: () -> Unit,
    onDeleted: () -> Unit,
) {
    val item = ws.items.find { it.id == itemId }
    if (item == null) {
        Column(
            modifier = Modifier.fillMaxSize().padding(24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            Text("This item no longer exists.", style = displayStyle(22))
            Spacer(Modifier.height(12.dp))
            Button(
                onClick = onBack,
                colors = ButtonDefaults.buttonColors(containerColor = Green),
                shape = RoundedCornerShape(14.dp),
            ) { Text("Back") }
        }
        return
    }

    val kind = item.kind
    val isScript = kind == ItemKind.Script
    val context = LocalContext.current

    var title by remember(itemId) {
        val fresh = item.title == kind.defaultTitle
        mutableStateOf(
            TextFieldValue(
                text = item.title,
                selection = if (fresh) TextRange(0, item.title.length) else TextRange(item.title.length),
            )
        )
    }
    var body by remember(itemId) {
        mutableStateOf(TextFieldValue(text = item.body, selection = TextRange(0)))
    }
    val tags = remember(itemId) { item.tags.toMutableStateList() }
    var tagInput by remember(itemId) { mutableStateOf("") }
    var favorite by remember(itemId) { mutableStateOf(item.favorite) }
    var lang by remember(itemId) { mutableStateOf(item.effectiveLang()) }
    var preview by remember(itemId) { mutableStateOf(false) }
    var confirmDelete by remember(itemId) { mutableStateOf(false) }
    var consoleText by remember(itemId) {
        mutableStateOf("Console is idle. Script runners (node, python, PowerShell) live in Planme for Windows.")
    }
    val titleFocus = remember(itemId) { FocusRequester() }
    val tagFocus = remember(itemId) { FocusRequester() }

    fun currentItem() = ws.items.find { it.id == itemId } ?: item

    fun sync(immediate: Boolean = false) {
        val cur = currentItem()
        vm.updateItem(
            cur.copy(
                title = title.text,
                body = body.text,
                tags = tags.toList(),
                favorite = favorite,
                lang = if (isScript) lang else cur.lang,
            ),
            immediate = immediate,
        )
    }

    LaunchedEffect(itemId) {
        if (item.title == kind.defaultTitle) {
            runCatching { titleFocus.requestFocus() }
        }
    }

    fun submitTag() {
        val raw = tagInput.trim().trimStart('#').lowercase(Locale.ENGLISH)
        tagInput = ""
        if (raw.isEmpty()) return
        val cleaned = raw
            .map { ch ->
                when {
                    ch.isLetterOrDigit() -> ch
                    ch == ' ' || ch == '_' || ch == '-' -> '-'
                    else -> '\u0000'
                }
            }
            .filter { it != '\u0000' }
            .joinToString("")
            .trim('-')
        if (cleaned.isNotEmpty() && tags.none { it.equals(cleaned, ignoreCase = true) }) {
            tags.add(cleaned)
            sync()
        }
        runCatching { tagFocus.requestFocus() }
    }

    fun doExport() {
        val current = currentItem().copy(
            title = title.text, body = body.text, tags = tags.toList(),
            favorite = favorite, lang = if (isScript) lang else item.lang,
        )
        val filename = if (isScript) {
            "${WorkspaceLogic.slugify(current.title.substringBeforeLast('.', current.title))}.${lang.extension}"
        } else {
            "${WorkspaceLogic.slugify(current.title)}.md"
        }
        runCatching {
            val base = context.getExternalFilesDir(null) ?: context.filesDir
            val dir = File(base, "exports")
            if (!dir.exists()) dir.mkdirs()
            File(dir, filename).writeText(current.body)
            Toast.makeText(context, "Exported to exports/$filename", Toast.LENGTH_SHORT).show()
        }.onFailure {
            Toast.makeText(context, "Export failed: ${it.message}", Toast.LENGTH_SHORT).show()
        }
    }

    Column(modifier = Modifier.fillMaxSize()) {
        // ---- Top bar ------------------------------------------------------
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedButton(
                onClick = onBack,
                shape = RoundedCornerShape(99.dp),
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
            ) {
                Icon(Icons.Filled.ArrowBack, contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(5.dp))
                Text("Back", fontFamily = ManropeFamily, fontWeight = FontWeight.SemiBold, color = Ink)
            }
            Spacer(Modifier.width(10.dp))
            KindTile(kind, size = 26.dp)
            Spacer(Modifier.width(7.dp))
            Text(
                text = "${kind.plural} · ${title.text.ifBlank { kind.defaultTitle }}",
                fontSize = 12.5.sp,
                color = Muted,
                fontFamily = ManropeFamily,
                maxLines = 1,
                modifier = Modifier.weight(1f),
            )
            IconButton(onClick = {
                favorite = !favorite
                val cur = currentItem()
                vm.updateItem(cur.copy(favorite = favorite), immediate = true)
            }) {
                Text(
                    if (favorite) "★" else "☆",
                    fontSize = 23.sp,
                    color = if (favorite) Amber else Muted,
                )
            }
            IconButton(onClick = { doExport() }) {
                Icon(Icons.Filled.Share, contentDescription = "Export", tint = InkSoft, modifier = Modifier.size(20.dp))
            }
            IconButton(onClick = { confirmDelete = true }) {
                Icon(Icons.Filled.Delete, contentDescription = "Delete", tint = ClayInk, modifier = Modifier.size(20.dp))
            }
        }

        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 6.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            if (!isScript) {
                // ---- Doc / Note -------------------------------------------
                Row(verticalAlignment = Alignment.CenterVertically) {
                    KindTile(kind, size = 30.dp)
                    Spacer(Modifier.width(9.dp))
                    Text(
                        when (kind) {
                            ItemKind.Doc -> "DOCUMENT"
                            ItemKind.Note -> "NOTE"
                            ItemKind.Script -> "SCRIPT"
                        },
                        fontSize = 10.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.4.sp,
                        color = kindInk(kind),
                        fontFamily = ManropeFamily,
                    )
                    Spacer(Modifier.weight(1f))
                    // Write / Preview segmented toggle
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(12.dp))
                            .background(CardSoft)
                            .border(1.dp, BorderColor, RoundedCornerShape(12.dp))
                            .padding(3.dp),
                    ) {
                        SegmentItem(
                            label = "Write",
                            icon = true,
                            selected = !preview,
                            onClick = { preview = false },
                        )
                        SegmentItem(
                            label = "Preview",
                            icon = false,
                            selected = preview,
                            onClick = { preview = true },
                        )
                    }
                }

                TextField(
                    value = title,
                    onValueChange = {
                        title = it
                        sync()
                    },
                    modifier = Modifier.fillMaxWidth().focusRequester(titleFocus),
                    placeholder = {
                        Text(
                            kind.defaultTitle,
                            fontFamily = SerifFamily,
                            fontSize = 36.sp,
                            color = Faint.copy(alpha = 0.7f),
                        )
                    },
                    textStyle = TextStyle(
                        fontFamily = SerifFamily,
                        fontSize = 36.sp,
                        color = Ink,
                    ),
                    singleLine = true,
                    colors = TextFieldDefaults.colors(
                        focusedContainerColor = Color.Transparent,
                        unfocusedContainerColor = Color.Transparent,
                        focusedIndicatorColor = Color.Transparent,
                        unfocusedIndicatorColor = Color.Transparent,
                    ),
                )

                val words = WorkspaceLogic.wordCount(body.text)
                val createdDate = remember(item.createdAt) {
                    val ms = parseOffsetMillis(item.createdAt)
                    if (ms > 0) {
                        Instant.ofEpochMilli(ms).atZone(ZoneId.systemDefault()).toLocalDate()
                            .format(DateTimeFormatter.ofPattern("MMM d, yyyy", Locale.ENGLISH))
                    } else ""
                }
                val meta = if (kind == ItemKind.Doc) {
                    "$words words · ${WorkspaceLogic.readMinutes(words)} min read · created $createdDate · edited ${WorkspaceLogic.relativeTime(item.updatedAt)}"
                } else {
                    "$words words · created $createdDate · edited ${WorkspaceLogic.relativeTime(item.updatedAt)}"
                }
                Text(meta, fontSize = 12.sp, color = Muted, fontFamily = ManropeFamily)

                // Tags row
                Row(
                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    for (tag in tags) {
                        Row(
                            modifier = Modifier
                                .clip(RoundedCornerShape(99.dp))
                                .background(kindSoft(kind))
                                .padding(start = 11.dp, end = 7.dp, top = 6.dp, bottom = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                "#$tag",
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = kindInk(kind),
                                fontFamily = ManropeFamily,
                            )
                            Spacer(Modifier.width(5.dp))
                            Text(
                                "×",
                                fontSize = 15.sp,
                                fontWeight = FontWeight.Bold,
                                color = kindInk(kind),
                                modifier = Modifier
                                    .clip(CircleShape)
                                    .clickable {
                                        tags.remove(tag)
                                        sync()
                                    }
                                    .padding(horizontal = 3.dp),
                            )
                        }
                    }
                    OutlinedTextField(
                        value = tagInput,
                        onValueChange = { value ->
                            tagInput = value
                            if (value.endsWith(",")) {
                                tagInput = value.dropLast(1)
                                submitTag()
                            }
                        },
                        modifier = Modifier.width(128.dp).focusRequester(tagFocus),
                        placeholder = { Text("+ Add tag", fontSize = 12.5.sp) },
                        singleLine = true,
                        shape = RoundedCornerShape(12.dp),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(onDone = { submitTag() }),
                        textStyle = LocalTextStyle.current.copy(fontFamily = ManropeFamily, fontSize = 12.5.sp),
                    )
                }

                // Markdown toolbar
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = CardSoft,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 8.dp, vertical = 4.dp),
                        horizontalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        val tools = listOf(
                            "H2", "H3", "B", "I", "Code", "Quote", "List", "Task", "1.", "Block", "Rule", "Link"
                        )
                        for (tool in tools) {
                            TextButton(
                                onClick = { body = applyMarkdownTool(body, tool); sync() },
                                contentPadding = PaddingValues(horizontal = 9.dp, vertical = 5.dp),
                            ) {
                                Text(
                                    tool,
                                    fontSize = 12.5.sp,
                                    fontWeight = when (tool) {
                                        "B" -> FontWeight.Bold
                                        else -> FontWeight.SemiBold
                                    },
                                    fontStyle = if (tool == "I") FontStyle.Italic else FontStyle.Normal,
                                    fontFamily = if (tool == "Code" || tool == "Block") MonoFamily else ManropeFamily,
                                    color = InkSoft,
                                )
                            }
                        }
                    }
                }

                if (preview) {
                    Surface(
                        shape = RoundedCornerShape(16.dp),
                        color = CardBg,
                        border = androidx.compose.foundation.BorderStroke(1.dp, BorderColor),
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Box(modifier = Modifier.padding(18.dp)) {
                            MarkdownPreview(body.text)
                        }
                    }
                } else {
                    TextField(
                        value = body,
                        onValueChange = {
                            body = it
                            sync()
                        },
                        modifier = Modifier.fillMaxWidth().heightIn(min = 340.dp),
                        textStyle = TextStyle(
                            fontFamily = ManropeFamily,
                            fontSize = 15.sp,
                            lineHeight = 23.sp,
                            color = Ink,
                        ),
                        shape = RoundedCornerShape(16.dp),
                        colors = TextFieldDefaults.colors(
                            focusedContainerColor = CardSoft,
                            unfocusedContainerColor = CardSoft,
                            focusedIndicatorColor = Color.Transparent,
                            unfocusedIndicatorColor = Color.Transparent,
                        ),
                    )
                }
            } else {
                // ---- Script workbench --------------------------------------
                ScriptWorkbench(
                    filename = title,
                    onFilenameChange = {
                        title = it
                        sync()
                    },
                    titleFocus = titleFocus,
                    body = body,
                    onBodyChange = {
                        body = it
                        sync()
                    },
                    lang = lang,
                    onLangChange = { newLang ->
                        if (newLang != lang) {
                            val oldExt = ".${lang.extension}"
                            val newExt = ".${newLang.extension}"
                            val name = title.text
                            val newName = if (name.endsWith(oldExt)) {
                                name.dropLast(oldExt.length) + newExt
                            } else name
                            val isStarter = body.text.isBlank() ||
                                body.text.trim() == lang.starterBody().trim()
                            if (isStarter) {
                                body = TextFieldValue(
                                    text = newLang.starterBody(),
                                    selection = TextRange(0),
                                )
                            }
                            title = TextFieldValue(text = newName, selection = TextRange(newName.length))
                            lang = newLang
                            sync(immediate = true)
                        }
                    },
                    editedRel = WorkspaceLogic.relativeTime(item.updatedAt),
                    consoleText = consoleText,
                    onRun = {
                        consoleText =
                            "${title.text.ifBlank { "script" }} — runners aren’t available on Android.\n" +
                                "Open this workspace in Planme for Windows to run it with node, python, or PowerShell."
                    },
                )
            }
            Spacer(Modifier.height(10.dp))
        }
    }

    if (confirmDelete) {
        AlertDialog(
            onDismissRequest = { confirmDelete = false },
            title = {
                Text(
                    "Delete this ${singularLabel(kind)}?",
                    fontFamily = SerifFamily,
                    fontSize = 22.sp,
                )
            },
            text = {
                Text(
                    "“${title.text.ifBlank { kind.defaultTitle }}” will be permanently removed from this workspace. This can’t be undone.",
                    fontFamily = ManropeFamily,
                    fontSize = 14.sp,
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        vm.deleteItem(itemId)
                        confirmDelete = false
                        onDeleted()
                    },
                    colors = ButtonDefaults.buttonColors(containerColor = ClayInk),
                    shape = RoundedCornerShape(12.dp),
                ) { Text("Delete forever") }
            },
            dismissButton = {
                TextButton(onClick = { confirmDelete = false }) { Text("Cancel") }
            },
            containerColor = CardBg,
        )
    }
}

private fun singularLabel(kind: ItemKind): String = when (kind) {
    ItemKind.Doc -> "document"
    ItemKind.Note -> "note"
    ItemKind.Script -> "script"
}

@Composable
private fun SegmentItem(label: String, icon: Boolean, selected: Boolean, onClick: () -> Unit) {
    Row(
        modifier = Modifier
            .clip(RoundedCornerShape(9.dp))
            .background(if (selected) CardBg else Color.Transparent)
            .clickable { onClick() }
            .padding(horizontal = 13.dp, vertical = 7.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon) {
            Icon(Icons.Filled.Edit, null, tint = Ink, modifier = Modifier.size(13.dp))
            Spacer(Modifier.width(5.dp))
        }
        Text(
            label,
            fontSize = 12.5.sp,
            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
            color = if (selected) Ink else Muted,
            fontFamily = ManropeFamily,
        )
    }
}

// ---------------------------------------------------------------------------
// Markdown toolbar transforms (operate on the current selection).
// ---------------------------------------------------------------------------

fun applyMarkdownTool(value: TextFieldValue, tool: String): TextFieldValue {
    val text = value.text
    val sel = value.selection
    val start = minOf(sel.start, sel.end)
    val end = maxOf(sel.start, sel.end)

    fun wrap(prefix: String, suffix: String, placeholder: String): TextFieldValue {
        val selected = text.substring(start, end)
        val inner = if (selected.isEmpty()) placeholder else selected
        val replacement = prefix + inner + suffix
        val newText = text.replaceRange(start, end, replacement)
        val innerStart = start + prefix.length
        return TextFieldValue(
            text = newText,
            selection = TextRange(innerStart, innerStart + inner.length),
        )
    }

    fun prefixLines(mapper: (String, Int) -> String): TextFieldValue {
        val lineStart = text.lastIndexOf('\n', start - 1).let { if (it < 0) 0 else it + 1 }
        var lineEnd = text.indexOf('\n', end)
        if (lineEnd < 0) lineEnd = text.length
        val region = text.substring(lineStart, lineEnd)
        val lines = region.split("\n")
        val transformed = lines.mapIndexed { idx, line -> mapper(line, idx) }.joinToString("\n")
        val newText = text.replaceRange(lineStart, lineEnd, transformed)
        val cursor = lineStart + transformed.length
        return TextFieldValue(text = newText, selection = TextRange(cursor))
    }

    fun stripHeading(line: String): String =
        line.replace(Regex("^#{1,6}\\s+"), "")

    return when (tool) {
        "H2" -> prefixLines { line, _ -> "## " + stripHeading(line) }
        "H3" -> prefixLines { line, _ -> "### " + stripHeading(line) }
        "B" -> wrap("**", "**", "bold")
        "I" -> wrap("*", "*", "italic")
        "Code" -> wrap("`", "`", "code")
        "Quote" -> prefixLines { line, _ -> if (line.startsWith(">")) line else "> $line" }
        "List" -> prefixLines { line, _ -> if (line.startsWith("- ")) line else "- $line" }
        "Task" -> prefixLines { line, _ ->
            val stripped = line.removePrefix("- ").removePrefix("* ")
            "- [ ] $stripped"
        }
        "1." -> prefixLines { line, idx -> "${idx + 1}. $line" }
        "Block" -> {
            val selected = text.substring(start, end).ifEmpty { "code" }
            val replacement = "```\n$selected\n```"
            val newText = text.replaceRange(start, end, replacement)
            val cursor = start + replacement.length
            TextFieldValue(text = newText, selection = TextRange(cursor))
        }
        "Rule" -> {
            val insertion = "\n\n---\n\n"
            val newText = text.replaceRange(start, end, insertion)
            val cursor = start + insertion.length
            TextFieldValue(text = newText, selection = TextRange(cursor))
        }
        "Link" -> {
            val selected = text.substring(start, end).ifEmpty { "link text" }
            val replacement = "[$selected](https://example.com)"
            val newText = text.replaceRange(start, end, replacement)
            val urlStart = start + selected.length + 3
            TextFieldValue(
                text = newText,
                selection = TextRange(urlStart, urlStart + "https://example.com".length),
            )
        }
        else -> value
    }
}

// ---------------------------------------------------------------------------
// Markdown preview renderer (headings, quotes, lists, tasks, code, rules,
// inline bold/italic/code/links).
// ---------------------------------------------------------------------------

@Composable
fun MarkdownPreview(md: String) {
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        var inCode = false
        val codeLines = mutableListOf<String>()
        for (raw in md.lines()) {
            val line = raw.trimEnd()
            if (line.trimStart().startsWith("```")) {
                if (inCode) {
                    Surface(
                        shape = RoundedCornerShape(12.dp),
                        color = CardSoft,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(
                            text = codeLines.joinToString("\n"),
                            fontFamily = MonoFamily,
                            fontSize = 12.5.sp,
                            lineHeight = 19.sp,
                            color = InkSoft,
                            modifier = Modifier.padding(14.dp),
                        )
                    }
                    codeLines.clear()
                    inCode = false
                } else {
                    inCode = true
                }
                continue
            }
            if (inCode) {
                codeLines.add(line)
                continue
            }
            val trimmed = line.trim()
            when {
                trimmed.isEmpty() -> Spacer(Modifier.height(2.dp))
                trimmed == "---" || trimmed == "***" || trimmed == "___" ->
                    HorizontalDivider(color = BorderStrong)
                trimmed.startsWith("# ") ->
                    Text(
                        inlineStyled(trimmed.removePrefix("# ")),
                        fontFamily = SerifFamily,
                        fontSize = 30.sp,
                        color = Ink,
                    )
                trimmed.startsWith("## ") ->
                    Text(
                        inlineStyled(trimmed.removePrefix("## ")),
                        fontFamily = SerifFamily,
                        fontSize = 24.sp,
                        color = Ink,
                    )
                trimmed.startsWith("### ") ->
                    Text(
                        inlineStyled(trimmed.removePrefix("### ")),
                        fontFamily = SerifFamily,
                        fontSize = 19.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = Ink,
                    )
                trimmed.startsWith(">") ->
                    Row {
                        Box(
                            Modifier.width(3.dp).heightIn(min = 20.dp)
                                .clip(RoundedCornerShape(2.dp)).background(Green)
                        )
                        Spacer(Modifier.width(11.dp))
                        Text(
                            inlineStyled(trimmed.removePrefix(">").trim()),
                            fontFamily = SerifFamily,
                            fontStyle = FontStyle.Italic,
                            fontSize = 16.sp,
                            lineHeight = 23.sp,
                            color = InkSoft,
                        )
                    }
                trimmed.startsWith("- [ ] ") || trimmed.startsWith("- [x] ") ||
                    trimmed.startsWith("- [X] ") ->
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        val done = trimmed.contains("[x]", ignoreCase = true)
                        Box(
                            modifier = Modifier.size(19.dp)
                                .clip(RoundedCornerShape(5.dp))
                                .background(if (done) Green else Color.Transparent)
                                .then(
                                    if (done) Modifier
                                    else Modifier.border(1.4.dp, Faint, RoundedCornerShape(5.dp))
                                ),
                            contentAlignment = Alignment.Center,
                        ) {
                            if (done) {
                                Icon(
                                    Icons.Filled.Check,
                                    contentDescription = null,
                                    tint = Color.White,
                                    modifier = Modifier.size(12.dp),
                                )
                            }
                        }
                        Spacer(Modifier.width(10.dp))
                        val bodyText = trimmed.substringAfter("] ").trimStart()
                        Text(
                            inlineStyled(bodyText),
                            fontFamily = ManropeFamily,
                            fontSize = 15.sp,
                            lineHeight = 22.sp,
                            color = if (done) Muted else Ink,
                            style = TextStyle(
                                textDecoration = if (done) TextDecoration.LineThrough else TextDecoration.None,
                                fontFamily = ManropeFamily,
                                fontSize = 15.sp,
                                lineHeight = 22.sp,
                            ),
                            modifier = Modifier.weight(1f),
                        )
                    }
                trimmed.startsWith("- ") || trimmed.startsWith("* ") ->
                    Row {
                        Text("•", color = GreenDark, fontSize = 15.sp)
                        Spacer(Modifier.width(9.dp))
                        Text(
                            inlineStyled(trimmed.substring(2)),
                            fontFamily = ManropeFamily,
                            fontSize = 15.sp,
                            lineHeight = 22.sp,
                            color = Ink,
                            modifier = Modifier.weight(1f),
                        )
                    }
                Regex("^\\d+\\.\\s+").containsMatchIn(trimmed) ->
                    Text(
                        inlineStyled(trimmed),
                        fontFamily = ManropeFamily,
                        fontSize = 15.sp,
                        lineHeight = 22.sp,
                        color = Ink,
                    )
                else ->
                    Text(
                        inlineStyled(trimmed),
                        fontFamily = ManropeFamily,
                        fontSize = 15.sp,
                        lineHeight = 23.sp,
                        color = Ink,
                    )
            }
        }
        if (inCode && codeLines.isNotEmpty()) {
            Surface(
                shape = RoundedCornerShape(12.dp),
                color = CardSoft,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(
                    text = codeLines.joinToString("\n"),
                    fontFamily = MonoFamily,
                    fontSize = 12.5.sp,
                    lineHeight = 19.sp,
                    color = InkSoft,
                    modifier = Modifier.padding(14.dp),
                )
            }
        }
    }
}

fun inlineStyled(text: String): AnnotatedString = buildAnnotatedString {
    var i = 0
    while (i < text.length) {
        when {
            text.startsWith("**", i) -> {
                val close = text.indexOf("**", i + 2)
                if (close < 0) {
                    append(text.substring(i))
                    i = text.length
                } else {
                    withStyle(SpanStyle(fontWeight = FontWeight.Bold)) {
                        append(text.substring(i + 2, close))
                    }
                    i = close + 2
                }
            }
            text.startsWith("__", i) -> {
                val close = text.indexOf("__", i + 2)
                if (close < 0) {
                    append(text.substring(i))
                    i = text.length
                } else {
                    withStyle(SpanStyle(fontWeight = FontWeight.Bold)) {
                        append(text.substring(i + 2, close))
                    }
                    i = close + 2
                }
            }
            text[i] == '`' -> {
                val close = text.indexOf('`', i + 1)
                if (close < 0) {
                    append(text.substring(i))
                    i = text.length
                } else {
                    withStyle(
                        SpanStyle(
                            fontFamily = MonoFamily,
                            color = GreenDark,
                            background = CardSoft,
                        )
                    ) {
                        append(text.substring(i + 1, close))
                    }
                    i = close + 1
                }
            }
            text[i] == '*' || text[i] == '_' -> {
                val marker = text[i]
                val close = text.indexOf(marker, i + 1)
                if (close < 0 || close == i + 1) {
                    append(text[i])
                    i++
                } else {
                    withStyle(SpanStyle(fontStyle = FontStyle.Italic)) {
                        append(text.substring(i + 1, close))
                    }
                    i = close + 1
                }
            }
            text[i] == '[' -> {
                val closeBracket = text.indexOf(']', i + 1)
                if (closeBracket > i && closeBracket + 1 < text.length &&
                    text[closeBracket + 1] == '('
                ) {
                    val closeParen = text.indexOf(')', closeBracket + 2)
                    if (closeParen > closeBracket) {
                        withStyle(
                            SpanStyle(
                                color = BlueInk,
                                textDecoration = TextDecoration.Underline,
                            )
                        ) {
                            append(text.substring(i + 1, closeBracket))
                        }
                        i = closeParen + 1
                    } else {
                        append(text[i])
                        i++
                    }
                } else {
                    append(text[i])
                    i++
                }
            }
            else -> {
                append(text[i])
                i++
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Script workbench (dark card: filename, language chips, code, console).
// Scripts are written/organised here; execution happens in the desktop app.
// ---------------------------------------------------------------------------

@Composable
private fun ScriptWorkbench(
    filename: TextFieldValue,
    onFilenameChange: (TextFieldValue) -> Unit,
    titleFocus: FocusRequester,
    body: TextFieldValue,
    onBodyChange: (TextFieldValue) -> Unit,
    lang: ScriptLang,
    onLangChange: (ScriptLang) -> Unit,
    editedRel: String,
    consoleText: String,
    onRun: () -> Unit,
) {
    Surface(
        shape = RoundedCornerShape(24.dp),
        color = CodeBg,
        border = androidx.compose.foundation.BorderStroke(1.dp, Color(0xFF243C30)),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column {
            // Header: traffic dots + filename pill + edited stamp.
            Row(
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.size(10.dp).clip(CircleShape).background(Clay))
                Spacer(Modifier.width(7.dp))
                Box(Modifier.size(10.dp).clip(CircleShape).background(Amber))
                Spacer(Modifier.width(7.dp))
                Box(Modifier.size(10.dp).clip(CircleShape).background(GreenBright))
                Spacer(Modifier.width(12.dp))
                TextField(
                    value = filename,
                    onValueChange = onFilenameChange,
                    modifier = Modifier.weight(1f).focusRequester(titleFocus),
                    leadingIcon = {
                        Text(
                            "</>",
                            fontFamily = MonoFamily,
                            fontWeight = FontWeight.Bold,
                            fontSize = 12.sp,
                            color = GreenBright,
                        )
                    },
                    placeholder = {
                        Text("script-name.js", fontFamily = MonoFamily, fontSize = 14.sp, color = HeroMuted)
                    },
                    textStyle = TextStyle(
                        fontFamily = MonoFamily,
                        fontSize = 14.sp,
                        color = CodeText,
                    ),
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    colors = TextFieldDefaults.colors(
                        focusedContainerColor = Color(0xFF22382D),
                        unfocusedContainerColor = Color(0xFF22382D),
                        focusedIndicatorColor = Color.Transparent,
                        unfocusedIndicatorColor = Color.Transparent,
                    ),
                )
                Spacer(Modifier.width(10.dp))
                Text(
                    "edited $editedRel",
                    fontSize = 10.sp,
                    color = HeroMuted,
                    fontFamily = ManropeFamily,
                    maxLines = 1,
                )
            }

            HorizontalDivider(color = Color(0xFF243C30))

            // Language chips + Run.
            Row(
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for (l in ScriptLang.entries) {
                    val selected = l == lang
                    val dot = when (l) {
                        ScriptLang.JavaScript -> AmberBright
                        ScriptLang.Python -> GreenBright
                        ScriptLang.PowerShell -> Color(0xFF7FD1FF)
                    }
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(99.dp))
                            .background(if (selected) Color(0xFF1E3A2C) else Color.Transparent)
                            .border(
                                1.dp,
                                if (selected) GreenBright else Color(0xFF33503F),
                                RoundedCornerShape(99.dp),
                            )
                            .clickable { onLangChange(l) }
                            .padding(horizontal = 12.dp, vertical = 8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(Modifier.size(7.dp).clip(CircleShape).background(dot))
                        Spacer(Modifier.width(7.dp))
                        Text(
                            l.label,
                            fontSize = 12.5.sp,
                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                            color = if (selected) GreenGlow else HeroMuted,
                            fontFamily = ManropeFamily,
                        )
                    }
                }
                Spacer(Modifier.weight(1f))
                Button(
                    onClick = onRun,
                    colors = ButtonDefaults.buttonColors(containerColor = Green),
                    shape = RoundedCornerShape(12.dp),
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 9.dp),
                ) {
                    Icon(Icons.Filled.PlayArrow, contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(Modifier.width(5.dp))
                    Text("Run", fontWeight = FontWeight.SemiBold)
                }
            }

            // Code editor with gutter.
            Row(modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp)) {
                val lineCount = maxOf(1, body.text.count { it == '\n' } + 1)
                Column(modifier = Modifier.width(28.dp)) {
                    for (n in 1..lineCount) {
                        Text(
                            text = "$n",
                            fontFamily = MonoFamily,
                            fontSize = 11.sp,
                            lineHeight = 20.sp,
                            color = Color(0xFF7E968A),
                            textAlign = androidx.compose.ui.text.style.TextAlign.End,
                            modifier = Modifier.fillMaxWidth().height(20.dp),
                        )
                    }
                }
                Box(
                    Modifier.padding(horizontal = 8.dp).width(1.dp).heightIn(min = 240.dp)
                        .background(Color(0xFF243C30))
                )
                TextField(
                    value = body,
                    onValueChange = onBodyChange,
                    modifier = Modifier.weight(1f).heightIn(min = 240.dp),
                    textStyle = TextStyle(
                        fontFamily = MonoFamily,
                        fontSize = 13.5.sp,
                        lineHeight = 20.sp,
                        color = CodeText,
                    ),
                    visualTransformation = CodeHighlightTransformation(lang),
                    shape = RoundedCornerShape(8.dp),
                    colors = TextFieldDefaults.colors(
                        focusedContainerColor = Color.Transparent,
                        unfocusedContainerColor = Color.Transparent,
                        focusedIndicatorColor = Color.Transparent,
                        unfocusedIndicatorColor = Color.Transparent,
                    ),
                    keyboardOptions = KeyboardOptions(autoCorrect = false),
                )
            }

            HorizontalDivider(color = Color(0xFF243C30))

            // Console.
            Column(modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        "CONSOLE",
                        fontSize = 9.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 1.4.sp,
                        color = HeroMuted,
                        fontFamily = ManropeFamily,
                    )
                    Spacer(Modifier.width(10.dp))
                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(99.dp))
                            .background(Color(0xFF22382D))
                            .padding(horizontal = 10.dp, vertical = 4.dp),
                    ) {
                        Text(
                            "Android",
                            fontSize = 10.5.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = GreenGlow,
                            fontFamily = ManropeFamily,
                        )
                    }
                }
                Spacer(Modifier.height(8.dp))
                Text(
                    text = consoleText,
                    fontFamily = MonoFamily,
                    fontSize = 12.sp,
                    lineHeight = 18.sp,
                    color = CodeText.copy(alpha = 0.85f),
                )
            }
        }
    }
}

/** Lightweight syntax highlighting for JS / Python / PowerShell. */
private class CodeHighlightTransformation(
    private val lang: ScriptLang,
) : VisualTransformation {

    private val keywords: Set<String> = when (lang) {
        ScriptLang.JavaScript -> setOf(
            "const", "let", "var", "new", "function", "return", "for", "of",
            "if", "else", "true", "false", "null", "undefined",
        )
        ScriptLang.Python -> setOf(
            "print", "for", "in", "if", "else", "elif", "return", "True",
            "False", "None", "import", "from", "def", "len", "range", "while",
        )
        ScriptLang.PowerShell -> setOf(
            "Write-Host", "Write-Output", "foreach", "if", "else", "return",
            "echo", "switch",
        )
    }

    override fun filter(text: AnnotatedString): TransformedText {
        val src = text.text
        val result = buildAnnotatedString {
            append(src)
            var i = 0
            while (i < src.length) {
                val c = src[i]
                val isLineComment = (lang == ScriptLang.JavaScript && src.startsWith("//", i)) ||
                    (lang != ScriptLang.JavaScript && c == '#')
                if (isLineComment) {
                    val nl = src.indexOf('\n', i)
                    val end = if (nl < 0) src.length else nl
                    addStyle(
                        SpanStyle(color = Color(0xFF8AA294), fontStyle = FontStyle.Italic),
                        i, end,
                    )
                    i = end
                    continue
                }
                if (c == '"' || c == '\'' || c == '`') {
                    var j = i + 1
                    while (j < src.length && src[j] != c) {
                        if (src[j] == '\\') j++
                        j++
                    }
                    val end = minOf(j + 1, src.length)
                    addStyle(SpanStyle(color = Color(0xFFE3C878)), i, end)
                    i = end
                    continue
                }
                if (c.isLetter() || c == '_' || c == '$') {
                    var j = i
                    while (j < src.length &&
                        (src[j].isLetterOrDigit() || src[j] == '_' || src[j] == '-' || src[j] == '$')
                    ) {
                        j++
                    }
                    val word = src.substring(i, j)
                    when {
                        word in keywords -> addStyle(
                            SpanStyle(color = Color(0xFFFF8FA3), fontWeight = FontWeight.Bold),
                            i, j,
                        )
                        word.length > 1 && word.firstOrNull()?.isUpperCase() == true ->
                            addStyle(SpanStyle(color = Color(0xFF7FD1FF)), i, j)
                    }
                    i = j
                    continue
                }
                i++
            }
        }
        return TransformedText(result, OffsetMapping.Identity)
    }
}
