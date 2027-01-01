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
import androidx.compose.ui.text.font.FontFamily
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
    val titleFocus = remember(itemId) { FocusRequester() }
    val tagFocus = remember(itemId) { FocusRequester() }

    fun currentItem() = ws.items.find { it.id == itemId } ?: item

    fun sync(immediate: Boolean = false) {
        if (immediate) {
            val cur = currentItem()
            vm.updateItem(
                cur.copy(
                    title = title.text,
                    body = body.text,
                    tags = tags.toList(),
                    favorite = favorite,
                    lang = lang,
                ),
                immediate = true,
            )
        } else {
            vm.applyLocalEdit(itemId, title.text, body.text, tags.toList(), favorite, lang)
        }
    }

    LaunchedEffect(itemId) {
        if (item.title == kind.defaultTitle) {
            runCatching { titleFocus.requestFocus() }
        }
    }

    // Never lose typed text: flush the debounced save when leaving the editor.
    DisposableEffect(itemId) {
        onDispose { vm.flushPending() }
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
            favorite = favorite, lang = lang,
        )
        val filename = "${WorkspaceLogic.slugify(current.title)}.md"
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
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
            ) {
                Icon(Icons.Filled.ArrowBack, contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(5.dp))
                Text("Back", fontFamily = FontFamily.SansSerif, fontWeight = FontWeight.SemiBold, color = Ink)
            }
            Spacer(Modifier.width(10.dp))
            KindTile(kind, size = 26.dp)
            Spacer(Modifier.width(7.dp))
            Text(
                text = "${kind.plural} · ${title.text.ifBlank { kind.defaultTitle }}",
                fontSize = 12.sp,
                color = Muted,
                fontFamily = FontFamily.SansSerif,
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
                .imePadding()
                .padding(horizontal = 20.dp, vertical = 6.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
                // ---- Doc / Note -------------------------------------------
                Row(verticalAlignment = Alignment.CenterVertically) {
                    KindTile(kind, size = 26.dp)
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
                        fontFamily = FontFamily.SansSerif,
                    )
                    Spacer(Modifier.weight(1f))
                    // Write / Preview segmented toggle
                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(12.dp))
                            .background(CardSoft)
                            .border(1.dp, BorderColor, RoundedCornerShape(12.dp))
                            .padding(2.dp),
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
                            fontFamily = FontFamily.SansSerif,
                            fontWeight = FontWeight.SemiBold,
                            fontSize = 24.sp,
                            color = Faint.copy(alpha = 0.7f),
                        )
                    },
                    textStyle = TextStyle(
                        fontFamily = FontFamily.SansSerif,
                        fontWeight = FontWeight.SemiBold,
                        fontSize = 24.sp,
                        lineHeight = 30.sp,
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
                Text(meta, fontSize = 11.sp, color = Muted, fontFamily = FontFamily.SansSerif, maxLines = 1)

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
                                .padding(start = 10.dp, end = 6.dp, top = 4.dp, bottom = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                "#$tag",
                                fontSize = 12.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = kindInk(kind),
                                fontFamily = FontFamily.SansSerif,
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
                        modifier = Modifier.width(128.dp).heightIn(min = 38.dp).focusRequester(tagFocus),
                        placeholder = { Text("+ Add tag", fontSize = 13.sp) },
                        singleLine = true,
                        shape = RoundedCornerShape(12.dp),
                        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                        keyboardActions = KeyboardActions(onDone = { submitTag() }),
                        textStyle = LocalTextStyle.current.copy(fontFamily = FontFamily.SansSerif, fontSize = 13.sp),
                    )
                }

                // Markdown toolbar
                Surface(
                    shape = RoundedCornerShape(14.dp),
                    color = CardSoft,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Row(
                        modifier = Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 8.dp, vertical = 2.dp),
                        horizontalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        val tools = listOf(
                            "H2", "H3", "B", "I", "Code", "Quote", "List", "Task", "1.", "Block", "Rule", "Link"
                        )
                        for (tool in tools) {
                            TextButton(
                                onClick = { body = applyMarkdownTool(body, tool); sync() },
                                contentPadding = PaddingValues(horizontal = 7.dp, vertical = 2.dp),
                            ) {
                                Text(
                                    tool,
                                    fontSize = 12.sp,
                                    fontWeight = when (tool) {
                                        "B" -> FontWeight.Bold
                                        else -> FontWeight.SemiBold
                                    },
                                    fontStyle = if (tool == "I") FontStyle.Italic else FontStyle.Normal,
                                    fontFamily = if (tool == "Code" || tool == "Block") MonoFamily else FontFamily.SansSerif,
                                    color = InkSoft,
                                )
                            }
                        }
                    }
                }

                if (preview) {
                    Column(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxWidth()
                            .verticalScroll(rememberScrollState()),
                    ) {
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
                        Spacer(Modifier.height(10.dp))
                    }
                } else {
                    TextField(
                        value = body,
                        onValueChange = {
                            body = it
                            sync()
                        },
                        modifier = Modifier.weight(1f).fillMaxWidth(),
                        placeholder = { Text("Start writing…", fontSize = 16.sp, color = Faint) },
                        textStyle = TextStyle(
                            fontFamily = FontFamily.SansSerif,
                            fontSize = 16.sp,
                            lineHeight = 24.sp,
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
            Spacer(Modifier.height(10.dp))
        }
    }

    if (confirmDelete) {
        AlertDialog(
            onDismissRequest = { confirmDelete = false },
            title = {
                Text(
                    "Delete this ${singularLabel(kind)}?",
                    fontFamily = FontFamily.SansSerif,
                    fontSize = 22.sp,
                )
            },
            text = {
                Text(
                    "“${title.text.ifBlank { kind.defaultTitle }}” will be permanently removed from this workspace. This can’t be undone.",
                    fontFamily = FontFamily.SansSerif,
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
            .padding(horizontal = 10.dp, vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (icon) {
            Icon(Icons.Filled.Edit, null, tint = Ink, modifier = Modifier.size(13.dp))
            Spacer(Modifier.width(5.dp))
        }
        Text(
            label,
            fontSize = 12.sp,
            fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
            color = if (selected) Ink else Muted,
            fontFamily = FontFamily.SansSerif,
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
                            fontSize = 12.sp,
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
                        fontFamily = FontFamily.SansSerif,
                        fontSize = 30.sp,
                        color = Ink,
                    )
                trimmed.startsWith("## ") ->
                    Text(
                        inlineStyled(trimmed.removePrefix("## ")),
                        fontFamily = FontFamily.SansSerif,
                        fontSize = 24.sp,
                        color = Ink,
                    )
                trimmed.startsWith("### ") ->
                    Text(
                        inlineStyled(trimmed.removePrefix("### ")),
                        fontFamily = FontFamily.SansSerif,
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
                            fontFamily = FontFamily.SansSerif,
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
                            fontFamily = FontFamily.SansSerif,
                            fontSize = 15.sp,
                            lineHeight = 22.sp,
                            color = if (done) Muted else Ink,
                            style = TextStyle(
                                textDecoration = if (done) TextDecoration.LineThrough else TextDecoration.None,
                                fontFamily = FontFamily.SansSerif,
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
                            fontFamily = FontFamily.SansSerif,
                            fontSize = 15.sp,
                            lineHeight = 22.sp,
                            color = Ink,
                            modifier = Modifier.weight(1f),
                        )
                    }
                Regex("^\\d+\\.\\s+").containsMatchIn(trimmed) ->
                    Text(
                        inlineStyled(trimmed),
                        fontFamily = FontFamily.SansSerif,
                        fontSize = 15.sp,
                        lineHeight = 22.sp,
                        color = Ink,
                    )
                else ->
                    Text(
                        inlineStyled(trimmed),
                        fontFamily = FontFamily.SansSerif,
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
                    fontSize = 12.sp,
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

