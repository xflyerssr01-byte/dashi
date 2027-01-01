package com.planme.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import com.planme.app.R

// Palette mirrors the desktop Planme theme: warm cream paper, deep forest
// greens, living accents.
val CreamBg = Color(0xFFF4F0E7)
val CardBg = Color(0xFFFFFCF6)
val CardSoft = Color(0xFFF7F1E6)
val Ink = Color(0xFF1C2A23)
val InkSoft = Color(0xFF43534A)
val Muted = Color(0xFF7A857C)
val Faint = Color(0xFFA8B0A4)
val BorderColor = Color(0xFFE3DCCB)
val BorderStrong = Color(0xFFCFC6AE)

val HeroBg = Color(0xFF14271F)
val HeroPanel = Color(0xFF1B3529)
val HeroPanelLine = Color(0xFF2E4A3C)
val HeroText = Color(0xFFF4F0E7)
val HeroMuted = Color(0xFF9DB3A6)
val HeroEmpty = Color(0xFF1E352A)
val HeroFuture = Color(0xFF263B31)
val HeroMissed = Color(0xFF6B4632)

val Green = Color(0xFF248F5C)
val GreenDark = Color(0xFF1B7A4C)
val GreenBright = Color(0xFF4CD18A)
val GreenGlow = Color(0xFF8EE3AE)
val GreenSoft = Color(0xFFDFF3E6)
val Amber = Color(0xFFD9A441)
val AmberInk = Color(0xFF9A6B1E)
val AmberSoft = Color(0xFFF7E8C8)
val AmberBright = Color(0xFFE3B34C)
val Clay = Color(0xFFC46A4A)
val ClayInk = Color(0xFF9C4A2E)
val ClaySoft = Color(0xFFF7E2D8)
val Blue = Color(0xFF3B6EA5)
val BlueInk = Color(0xFF2B5583)
val BlueSoft = Color(0xFFDEEAF6)
val Violet = Color(0xFF7A5CA8)
val VioletInk = Color(0xFF5B4390)
val VioletSoft = Color(0xFFEAE4F7)

val CodeBg = Color(0xFF0F1F18)
val CodeText = Color(0xFFE8F0E9)

fun greenShade(planned: Int): Color = when {
    planned <= 1 -> Color(0xFF1F7953)
    planned == 2 -> Color(0xFF269261)
    planned == 3 -> Color(0xFF31AD73)
    planned == 4 -> Color(0xFF48CA89)
    else -> Color(0xFF77E3A6)
}

// ---------------------------------------------------------------------------
// Bundled fonts (same families as desktop: Instrument Serif, Manrope,
// JetBrains Mono).
// ---------------------------------------------------------------------------

val ManropeFamily = FontFamily(
    Font(R.font.manrope_regular, FontWeight.Normal),
    Font(R.font.manrope_medium, FontWeight.Medium),
    Font(R.font.manrope_semibold, FontWeight.SemiBold),
    Font(R.font.manrope_bold, FontWeight.Bold),
    Font(R.font.manrope_extrabold, FontWeight.ExtraBold),
)

val SerifFamily = FontFamily(
    Font(R.font.instrument_serif, FontWeight.Normal),
    Font(R.font.instrument_serif_italic, FontWeight.Normal, FontStyle.Italic),
)

val SerifItalicFamily = FontFamily(
    Font(R.font.instrument_serif_italic, FontWeight.Normal, FontStyle.Italic),
)

val MonoFamily = FontFamily(
    Font(R.font.jetbrains_mono, FontWeight.Normal),
    Font(R.font.jetbrains_mono_bold, FontWeight.Bold),
)

fun displayStyle(size: Int) = TextStyle(
    fontFamily = SerifFamily,
    fontWeight = FontWeight.Normal,
    fontSize = size.sp,
    color = Ink,
)

@Composable
fun PlanmeTheme(content: @Composable () -> Unit) {
    val scheme = lightColorScheme(
        primary = Green,
        onPrimary = Color.White,
        primaryContainer = GreenSoft,
        onPrimaryContainer = GreenDark,
        secondary = GreenDark,
        onSecondary = Color.White,
        background = CreamBg,
        onBackground = Ink,
        surface = CardBg,
        onSurface = Ink,
        surfaceVariant = CardSoft,
        onSurfaceVariant = InkSoft,
        outline = BorderColor,
        outlineVariant = BorderStrong,
        error = ClayInk,
        errorContainer = ClaySoft,
    )
    val typography = Typography(
        bodyLarge = TextStyle(fontFamily = ManropeFamily, fontSize = 15.sp, color = Ink),
        bodyMedium = TextStyle(fontFamily = ManropeFamily, fontSize = 13.5.sp, color = Ink),
        bodySmall = TextStyle(fontFamily = ManropeFamily, fontSize = 12.sp, color = InkSoft),
        titleLarge = TextStyle(fontFamily = SerifFamily, fontSize = 28.sp, color = Ink),
        titleMedium = TextStyle(
            fontFamily = ManropeFamily, fontSize = 16.sp,
            fontWeight = FontWeight.Bold, color = Ink,
        ),
        labelLarge = TextStyle(
            fontFamily = ManropeFamily, fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold, color = Ink,
        ),
    )
    MaterialTheme(colorScheme = scheme, typography = typography, content = content)
}
