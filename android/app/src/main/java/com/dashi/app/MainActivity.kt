package com.dashi.app

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import com.dashi.app.ui.DashiApp
import com.dashi.app.ui.DashiTheme
import com.dashi.app.ui.DashiViewModel
import kotlinx.coroutines.flow.MutableStateFlow

class MainActivity : ComponentActivity() {

    private val vm: DashiViewModel by viewModels()
    private val destFlow = MutableStateFlow<String?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        destFlow.value = intent?.getStringExtra("dest")
        setContent {
            DashiTheme {
                val dest by destFlow.collectAsState()
                DashiApp(
                    vm = vm,
                    dest = dest,
                    onConsumeDest = { destFlow.value = null },
                )
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        destFlow.value = intent.getStringExtra("dest") ?: "home"
    }
}
