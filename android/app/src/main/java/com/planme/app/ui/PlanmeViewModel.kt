package com.planme.app.ui

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.planme.app.model.Category
import com.planme.app.model.Item
import com.planme.app.model.ItemKind
import com.planme.app.model.Priority
import com.planme.app.model.ScriptLang
import com.planme.app.model.TaskItem
import com.planme.app.model.WorkspaceData
import com.planme.app.model.WorkspaceStore
import com.planme.app.model.newId
import com.planme.app.model.nowIso
import com.planme.app.widget.WidgetUpdater
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import java.time.LocalDate

/**
 * Holds the workspace and persists every change to workspace.json
 * (same schema as the desktop app), then refreshes the home-screen widgets.
 */
class PlanmeViewModel(application: Application) : AndroidViewModel(application) {

    private val store = WorkspaceStore(application)

    val workspace = MutableStateFlow(store.load())

    private var persistJob: Job? = null

    /** Immediate persist + widget refresh (tasks, creates, deletes). */
    private fun commit(next: WorkspaceData) {
        workspace.value = next
        persistJob?.cancel()
        viewModelScope.launch(Dispatchers.IO) {
            store.save(next)
            WidgetUpdater.updateAll(getApplication())
        }
    }

    /** Debounced persist for editor keystrokes: state updates instantly,
     *  the file (and widgets) catch up ~800ms after typing stops. */
    private fun commitDraft(next: WorkspaceData) {
        workspace.value = next
        persistJob?.cancel()
        persistJob = viewModelScope.launch(Dispatchers.IO) {
            delay(800)
            store.save(next)
            WidgetUpdater.updateAll(getApplication())
        }
    }

    override fun onCleared() {
        persistJob?.cancel()
        runCatching { store.save(workspace.value) }
        super.onCleared()
    }

    // ---- owner ------------------------------------------------------------

    fun setOwner(name: String) {
        val clean = name.trim()
        if (clean.isEmpty()) return
        commit(workspace.value.copy(owner = clean))
    }

    // ---- tasks --------------------------------------------------------------

    fun addTask(title: String, due: LocalDate, category: Category, priority: Priority): String? {
        val clean = title.trim()
        if (clean.isEmpty()) return null
        val now = nowIso()
        val task = TaskItem(
            id = newId("task"),
            title = clean,
            category = category,
            priority = priority,
            due = due.toString(),
            done = false,
            createdAt = now,
        )
        // Newest first — the stored order is the display order on desktop too.
        commit(workspace.value.copy(tasks = listOf(task) + workspace.value.tasks))
        return task.id
    }

    fun toggleTask(id: String) {
        val now = nowIso()
        val tasks = workspace.value.tasks.map { task ->
            if (task.id == id) {
                val done = !task.done
                task.copy(done = done, completedAt = if (done) now else null)
            } else task
        }
        commit(workspace.value.copy(tasks = tasks))
    }

    fun deleteTask(id: String) {
        commit(workspace.value.copy(tasks = workspace.value.tasks.filter { it.id != id }))
    }

    // ---- items --------------------------------------------------------------

    fun createItem(kind: ItemKind): Item {
        val now = nowIso()
        val item = Item(
            id = newId(
                when (kind) {
                    ItemKind.Doc -> "doc"
                    ItemKind.Note -> "note"
                    ItemKind.Script -> "script"
                }
            ),
            kind = kind,
            title = kind.defaultTitle,
            body = kind.starterBody(),
            lang = if (kind == ItemKind.Script) ScriptLang.JavaScript else null,
            createdAt = now,
            updatedAt = now,
        )
        commit(workspace.value.copy(items = listOf(item) + workspace.value.items))
        return item
    }

    /** Save an edited item (editor calls this as the user types). */
    fun updateItem(item: Item, immediate: Boolean = false) {
        val now = nowIso()
        val touched = item.copy(updatedAt = now)
        val items = workspace.value.items.map { if (it.id == item.id) touched else it }
        val next = workspace.value.copy(items = items)
        if (immediate) commit(next) else commitDraft(next)
    }

    fun deleteItem(id: String) {
        commit(workspace.value.copy(items = workspace.value.items.filter { it.id != id }))
    }

    fun toggleFavorite(id: String) {
        val items = workspace.value.items.map {
            if (it.id == id) it.copy(favorite = !it.favorite, updatedAt = nowIso()) else it
        }
        commit(workspace.value.copy(items = items))
    }
}
