package io.github.rhavans.regem

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            SkeletonScreen()
        }
    }
}

@Composable
private fun SkeletonScreen() {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(Color(0xFF111417))
    ) {
        Column(modifier = Modifier.padding(24.dp)) {
            Text(
                text = "REGEM",
                color = Color(0xFFE8B33D),
                fontSize = 28.sp
            )
            Text(
                text = "M0 skeleton. The Rust core is not wired into this screen yet.",
                color = Color(0xFFC9D1D9),
                modifier = Modifier.padding(top = 12.dp)
            )
        }
    }
}
