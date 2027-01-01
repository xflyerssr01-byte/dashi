package com.planme.app

import android.content.Intent
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import com.planme.app.ui.PlanmeApp
import com.planme.app.ui.PlanmeTheme
import com.planme.app.ui.PlanmeViewModel
import kotlinx.coroutines.flow.MutableStateFlow

class MainActivity : ComponentActivity() {

    private val vm: PlanmeViewModel by viewModels()
    private val destFlow = MutableStateFlow<String?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        destFlow.value = intent?.getStringExtra("dest")
        setContent {
            PlanmeTheme {
                val dest by destFlow.collectAsState()
                PlanmeApp(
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
