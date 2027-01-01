package com.planme.app.model

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.time.LocalDate
import java.time.OffsetDateTime
import java.time.format.DateTimeFormatter
import java.time.temporal.ChronoUnit
import java.util.Locale
import java.util.UUID

// ---------------------------------------------------------------------------
// Entities — mirror the desktop (Rust) workspace.json schema exactly, so a
// workspace file travels between Planme for Windows and Planme for Android.
// ---------------------------------------------------------------------------

enum class ItemKind(val label: String, val plural: String, val defaultTitle: String) {
    Doc("Doc", "Documents", "Untitled doc"),
    Note("Note", "Notes", "Untitled note"),
    Script("Script", "Scripts", "untitled.js");

    fun starterBody(): String = when (this) {
        Doc -> ""
        Note -> ""
        Script -> ScriptLang.JavaScript.starterBody()
    }
}

enum class ScriptLang(val label: String, val extension: String) {
    JavaScript("JavaScript", "js"),
    Python("Python", "py"),
    PowerShell("PowerShell", "ps1");

    fun starterBody(): String = when (this) {
        JavaScript -> "// A fresh script. Press Run to see it come alive.\nconsole.log(\"Hello from Planme\");\n"
        Python -> "# A fresh Python script.\nprint(\"Hello from Planme\")\n"
        PowerShell -> "# A fresh PowerShell script.\nWrite-Host \"Hello from Planme\"\n"
    }
}

enum class Category(val label: String) {
    Work("Work"), Personal("Personal"), Learning("Learning"), Health("Health");

    fun next(): Category = entries[(ordinal + 1) % entries.size]
}

enum class Priority(val label: String) {
    Low("Low"), Medium("Medium"), High("High");

    fun next(): Priority = entries[(ordinal + 1) % entries.size]
}

data class Item(
    val id: String,
    val kind: ItemKind,
    val title: String,
    val body: String,
    val tags: List<String> = emptyList(),
    val favorite: Boolean = false,
    val lang: ScriptLang? = null,
    val createdAt: String,
    val updatedAt: String,
) {
    fun effectiveLang(): ScriptLang = lang ?: ScriptLang.JavaScript
    fun updatedMillis(): Long = parseOffsetMillis(updatedAt)
}

data class TaskItem(
    val id: String,
    val title: String,
    val category: Category,
    val priority: Priority,
    val due: String,
    val done: Boolean = false,
    val createdAt: String,
    val completedAt: String? = null,
)

data class DayLog(val planned: Int, val done: Int)

data class WorkspaceData(
    val version: Int = 1,
    val owner: String = "friend",
    val items: List<Item> = emptyList(),
    val tasks: List<TaskItem> = emptyList(),
    val history: Map<String, DayLog> = emptyMap(),
) {
    fun countKind(kind: ItemKind): Int = items.count { it.kind == kind }

    fun recentItems(n: Int): List<Item> =
        items.sortedByDescending { it.updatedMillis() }.take(n)

    fun allTags(): List<String> {
        val counts = mutableMapOf<String, Int>()
        for (item in items) for (tag in item.tags) counts[tag] = (counts[tag] ?: 0) + 1
        return counts.entries
            .sortedWith(compareByDescending<Map.Entry<String, Int>> { it.value }.thenBy { it.key })
            .map { it.key }
    }

    fun firstName(): String {
        val name = owner.trim()
        if (name.isEmpty()) return "friend"
        val first = name.split(Regex("\\s+")).firstOrNull() ?: name
        return first.replaceFirstChar { it.titlecase(Locale.ENGLISH) }
    }
}

data class DayStat(val planned: Int, val done: Int) {
    fun complete(): Boolean = planned > 0 && done >= planned
    fun remaining(): Int = (planned - done).coerceAtLeast(0)
    fun ratio(): Float = if (planned == 0) 0f else (done.toFloat() / planned).coerceIn(0f, 1f)
}

// ---------------------------------------------------------------------------
// Logic — ported from the desktop model so streaks/green days match exactly.
// ---------------------------------------------------------------------------

object WorkspaceLogic {

    fun dayStat(ws: WorkspaceData, date: LocalDate): DayStat {
        val key = date.toString()
        var planned = 0
        var done = 0
        for (task in ws.tasks) {
            if (task.due == key) {
                planned++
                if (task.done) done++
            }
        }
        if (planned > 0) return DayStat(planned, done)
        val log = ws.history[key]
        return if (log != null) DayStat(log.planned, log.done) else DayStat(0, 0)
    }

    fun isComplete(ws: WorkspaceData, date: LocalDate): Boolean = dayStat(ws, date).complete()

    fun tasksFor(ws: WorkspaceData, date: LocalDate): List<TaskItem> =
        ws.tasks.filter { it.due == date.toString() }

    fun earliestDate(ws: WorkspaceData): LocalDate? {
        var earliest: LocalDate? = ws.history.keys.minByOrNull { it }
            ?.let { runCatching { LocalDate.parse(it) }.getOrNull() }
        for (task in ws.tasks) {
            val due = runCatching { LocalDate.parse(task.due) }.getOrNull() ?: continue
            earliest = if (earliest == null || due.isBefore(earliest)) due else earliest
        }
        return earliest
    }

    fun currentStreak(ws: WorkspaceData, today: LocalDate): Int {
        var start = if (isComplete(ws, today)) {
            today
        } else {
            today.minusDays(1)
        }
        val earliest = earliestDate(ws) ?: return 0
        var streak = 0
        while (!start.isBefore(earliest)) {
            if (isComplete(ws, start)) {
                streak++
                start = start.minusDays(1)
            } else {
                break
            }
        }
        return streak
    }

    fun bestStreak(ws: WorkspaceData, today: LocalDate): Int {
        val earliest = earliestDate(ws) ?: return 0
        var best = 0
        var run = 0
        var d = earliest
        while (!d.isAfter(today)) {
            if (isComplete(ws, d)) {
                run++
                if (run > best) best = run
            } else {
                run = 0
            }
            d = d.plusDays(1)
        }
        return best
    }

    fun completionRate(ws: WorkspaceData, today: LocalDate, windowDays: Int): Float {
        val start = today.minusDays((windowDays - 1).toLong())
        var plannedDays = 0
        var completeDays = 0
        var d = start
        while (!d.isAfter(today)) {
            val s = dayStat(ws, d)
            if (s.planned > 0) {
                plannedDays++
                if (s.complete()) completeDays++
            }
            d = d.plusDays(1)
        }
        return if (plannedDays == 0) 0f else completeDays.toFloat() / plannedDays.toFloat()
    }

    fun greenDaysTotal(ws: WorkspaceData, today: LocalDate): Int {
        val earliest = earliestDate(ws) ?: return 0
        var count = 0
        var d = earliest
        while (!d.isAfter(today)) {
            if (isComplete(ws, d)) count++
            d = d.plusDays(1)
        }
        return count
    }

    fun greetingForHour(hour: Int): String = when {
        hour < 12 -> "Good morning"
        hour < 17 -> "Good afternoon"
        else -> "Good evening"
    }

    fun relativeTime(iso: String, nowMillis: Long = System.currentTimeMillis()): String {
        val then = parseOffsetMillis(iso)
        if (then <= 0L) return ""
        return relativeTimeMillis(then, nowMillis)
    }

    fun relativeTimeMillis(then: Long, now: Long = System.currentTimeMillis()): String {
        val diff = (now - then).coerceAtLeast(0)
        val minutes = diff / 60_000
        return when {
            minutes < 1 -> "just now"
            minutes < 60 -> "${minutes}m ago"
            minutes < 1440 -> "${minutes / 60}h ago"
            minutes < 14400 -> "${minutes / 1440}d ago"
            else -> formatShortDateTime(then)
        }
    }

    private val shortDateFmt: DateTimeFormatter =
        DateTimeFormatter.ofPattern("MMM d", Locale.ENGLISH)

    fun formatShortDateTime(millis: Long): String =
        java.time.Instant.ofEpochMilli(millis).atZone(java.time.ZoneId.systemDefault())
            .format(shortDateFmt)

    fun wordCount(text: String): Int {
        val cleaned = stripMarkdown(text)
        if (cleaned.isBlank()) return 0
        return cleaned.split(Regex("\\s+")).count { it.isNotBlank() }
    }

    fun readMinutes(words: Int): Int = maxOf(1, (words + 199) / 200)

    /** Crude markdown strip for excerpts/word counts (mirrors the desktop). */
    fun stripMarkdown(md: String): String {
        var s = md
        s = s.replace(Regex("```[a-zA-Z]*"), " ")
        s = s.replace(Regex("!\\[[^\\]]*\\]\\([^)]*\\)"), " ")
        s = s.replace(Regex("\\[([^\\]]*)\\]\\([^)]*\\)"), "$1")
        s = s.replace(Regex("(?m)^#{1,6}\\s+"), "")
        s = s.replace(Regex("(?m)^>\\s?"), "")
        s = s.replace(Regex("(?m)^\\s*-\\s+\\[[ xX]\\]\\s+"), "")
        s = s.replace(Regex("(?m)^\\s*[-*+]\\s+"), "")
        s = s.replace(Regex("(?m)^\\s*\\d+\\.\\s+"), "")
        s = s.replace("**", "").replace("__", "")
        s = s.replace("*", "").replace("_", "").replace("`", "")
        s = s.replace('>', ' ').replace('#', ' ')
        return s.replace(Regex("\\s+"), " ").trim()
    }

    fun excerpt(md: String, maxChars: Int): String {
        val s = stripMarkdown(md)
        if (s.length <= maxChars) return s
        val cut = s.take(maxChars)
        val lastSpace = cut.lastIndexOf(' ')
        val trimmed = if (lastSpace > maxChars / 2) cut.substring(0, lastSpace) else cut
        return trimmed.trimEnd() + " …"
    }

    fun slugify(title: String): String {
        val slug = title.lowercase(Locale.ENGLISH)
            .replace(Regex("[^a-z0-9]+"), "-")
            .trim('-')
        return slug.ifEmpty { "untitled" }
    }

    fun daysBetween(a: LocalDate, b: LocalDate): Long = ChronoUnit.DAYS.between(a, b)
}

fun parseOffsetMillis(iso: String?): Long {
    if (iso.isNullOrBlank()) return 0L
    return runCatching { OffsetDateTime.parse(iso).toInstant().toEpochMilli() }
        .getOrElse {
            runCatching { java.time.LocalDateTime.parse(iso).atZone(java.time.ZoneId.systemDefault()).toInstant().toEpochMilli() }
                .getOrDefault(0L)
        }
}

fun nowIso(): String = OffsetDateTime.now().toString()

fun newId(prefix: String): String = "$prefix-${UUID.randomUUID()}"

// ---------------------------------------------------------------------------
// Persistence — workspace.json in internal storage, same schema as desktop.
// ---------------------------------------------------------------------------

class WorkspaceStore(private val context: Context) {

    val file: File get() = File(context.filesDir, FILE_NAME)

    fun load(): WorkspaceData {
        val f = file
        if (!f.exists()) {
            val blank = WorkspaceData(owner = "friend")
            runCatching { save(blank) }
            return blank
        }
        return runCatching {
            fromJson(JSONObject(f.readText()))
        }.getOrElse {
            // Keep a backup and start clean, exactly like the desktop app.
            runCatching {
                val backup = File(context.filesDir, "workspace.json.bak")
                f.copyTo(backup, overwrite = true)
            }
            WorkspaceData(owner = "friend").also { save(it) }
        }
    }

    fun loadOrBlank(): WorkspaceData =
        if (!file.exists()) WorkspaceData(owner = "friend")
        else runCatching { fromJson(JSONObject(file.readText())) }.getOrDefault(WorkspaceData())

    private val saveLock = Any()

    fun save(ws: WorkspaceData) {
        synchronized(saveLock) {
            runCatching {
                val dir = context.filesDir
                if (!dir.exists()) dir.mkdirs()
                // Unique temp name per writer so concurrent saves can never
                // truncate each other's file (the old shared tmp name could
                // corrupt workspace.json when two saves overlapped).
                val tmp = File(dir, "workspace.json.tmp.${System.nanoTime()}")
                tmp.writeText(toJson(ws).toString())
                // Atomic-ish replace, mirroring the desktop writer.
                if (!tmp.renameTo(file)) {
                    file.writeText(tmp.readText())
                    tmp.delete()
                }
            }.onFailure { android.util.Log.e("PlanmeStore", "workspace save failed", it) }
        }
    }

    companion object {
        const val FILE_NAME = "workspace.json"
    }
}

fun toJson(ws: WorkspaceData): JSONObject {
    val root = JSONObject()
    root.put("version", ws.version)
    root.put("owner", ws.owner)

    val items = JSONArray()
    for (item in ws.items) {
        val o = JSONObject()
        o.put("id", item.id)
        o.put("kind", item.kind.name)
        o.put("title", item.title)
        o.put("body", item.body)
        val tags = JSONArray()
        for (t in item.tags) tags.put(t)
        o.put("tags", tags)
        o.put("favorite", item.favorite)
        if (item.lang != null) o.put("lang", item.lang.name) else o.put("lang", JSONObject.NULL)
        o.put("created_at", item.createdAt)
        o.put("updated_at", item.updatedAt)
        items.put(o)
    }
    root.put("items", items)

    val tasks = JSONArray()
    for (task in ws.tasks) {
        val o = JSONObject()
        o.put("id", task.id)
        o.put("title", task.title)
        o.put("category", task.category.name)
        o.put("priority", task.priority.name)
        o.put("due", task.due)
        o.put("done", task.done)
        o.put("created_at", task.createdAt)
        if (task.completedAt != null) o.put("completed_at", task.completedAt)
        else o.put("completed_at", JSONObject.NULL)
        tasks.put(o)
    }
    root.put("tasks", tasks)

    val history = JSONObject()
    for ((date, log) in ws.history) {
        val o = JSONObject()
        o.put("planned", log.planned)
        o.put("done", log.done)
        history.put(date, o)
    }
    root.put("history", history)
    return root
}

fun fromJson(root: JSONObject): WorkspaceData {
    val owner = root.optString("owner", "friend").ifBlank { "friend" }

    val items = mutableListOf<Item>()
    val itemsArr = root.optJSONArray("items") ?: JSONArray()
    for (i in 0 until itemsArr.length()) {
        val o = itemsArr.optJSONObject(i) ?: continue
        val kind = runCatching { ItemKind.valueOf(o.optString("kind", "Doc")) }
            .getOrDefault(ItemKind.Doc)
        val langRaw = o.optString("lang", "")
        val lang = if (langRaw.isBlank() || o.isNull("lang")) {
            if (kind == ItemKind.Script) ScriptLang.JavaScript else null
        } else {
            runCatching { ScriptLang.valueOf(langRaw) }.getOrNull()
        }
        val tags = mutableListOf<String>()
        val tagsArr = o.optJSONArray("tags")
        if (tagsArr != null) for (j in 0 until tagsArr.length()) tags.add(tagsArr.optString(j))
        items.add(
            Item(
                id = o.optString("id_", o.optString("id")).ifBlank { newId("item") },
                kind = kind,
                title = o.optString("title", kind.defaultTitle),
                body = o.optString("body", ""),
                tags = tags,
                favorite = o.optBoolean("favorite", false),
                lang = lang,
                createdAt = o.optString("created_at", nowIso()),
                updatedAt = o.optString("updated_at", o.optString("created_at", nowIso())),
            )
        )
    }

    val tasks = mutableListOf<TaskItem>()
    val tasksArr = root.optJSONArray("tasks") ?: JSONArray()
    for (i in 0 until tasksArr.length()) {
        val o = tasksArr.optJSONObject(i) ?: continue
        val due = o.optString("due", "")
        if (due.isBlank()) continue
        tasks.add(
            TaskItem(
                id = o.optString("id").ifBlank { newId("task") },
                title = o.optString("title", ""),
                category = runCatching { Category.valueOf(o.optString("category", "Work")) }
                    .getOrDefault(Category.Work),
                priority = runCatching { Priority.valueOf(o.optString("priority", "Medium")) }
                    .getOrDefault(Priority.Medium),
                due = due,
                done = o.optBoolean("done", false),
                createdAt = o.optString("created_at", nowIso()),
                completedAt = if (o.isNull("completed_at")) null
                else o.optString("completed_at").ifBlank { null },
            )
        )
    }

    val history = mutableMapOf<String, DayLog>()
    val historyObj = root.optJSONObject("history")
    if (historyObj != null) {
        val keys = historyObj.keys()
        while (keys.hasNext()) {
            val key = keys.next()
            val o = historyObj.optJSONObject(key) ?: continue
            history[key] = DayLog(o.optInt("planned", 0), o.optInt("done", 0))
        }
    }

    return WorkspaceData(
        version = root.optInt("version", 1),
        owner = owner,
        items = items,
        tasks = tasks,
        history = history,
    )
}
