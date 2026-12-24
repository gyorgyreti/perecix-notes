package hu.perecix.notes.mobile

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Typeface
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.text.TextUtils
import androidx.core.content.res.ResourcesCompat
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow

/** The note's drawing on the system's surfaces. The app's font can appear there only as a picture. */
internal class Paper(private val ctx: Context, private val state: State) {
    private val dp = ctx.resources.displayMetrics.density
    private val font: Typeface = (if (state.handwriting) runCatching { ResourcesCompat.getFont(ctx, R.font.patrick_hand) }.getOrNull() else null) ?: Typeface.DEFAULT

    private fun mix(a: Int, b: Int, t: Float): Int {
        fun ch(x: Int, y: Int) = (x + (y - x) * t).toInt()
        return Color.rgb(ch(Color.red(a), Color.red(b)), ch(Color.green(a), Color.green(b)), ch(Color.blue(a), Color.blue(b)))
    }

    /** At night the paper is 17% darker; the stored colour does not change. */
    fun color(hex: String): Int {
        val c = runCatching { Color.parseColor(hex) }.getOrDefault(0xFFFFF799.toInt())
        return if (state.dark) mix(c, 0xFF17191C.toInt(), 0.17f) else c
    }

    /** From the font size set on the computer (12 by default), one easy to read on a phone, the same as on the board. */
    private fun textSize(fontSize: Int, base: Float): Float {
        val size = base * (fontSize / 12f).pow(0.7f) * (if (state.handwriting) 1f else 0.8f)
        return size.coerceIn(13f, 44f) * dp * min(ctx.resources.configuration.fontScale, 1.5f)
    }

    private fun drawText(c: Canvas, text: String, size: Float, left: Float, top: Float, width: Float, height: Float, center: Boolean) {
        val p = TextPaint(Paint.ANTI_ALIAS_FLAG).apply { typeface = font; textSize = size; color = INK }
        val w = max(1, width.toInt())
        fun build(lines: Int) = StaticLayout.Builder.obtain(text, 0, text.length, p, w)
            .setAlignment(Layout.Alignment.ALIGN_NORMAL).setIncludePad(false).setMaxLines(lines).setEllipsize(TextUtils.TruncateAt.END).build()
        val line = p.fontMetrics.let { it.descent - it.ascent }
        val lines = max(1, (height / line).toInt())
        // StaticLayout limits only the number of lines, so we work it out from the height.
        val l = build(lines)
        c.save()
        c.translate(left, if (center) top + max(0f, (height - l.height) / 2) else top)
        l.draw(c)
        c.restore()
    }

    /** A whole note with its header and folded corner, `w`×`h` dp large. */
    fun note(text: String, colorHex: String, fontSize: Int, w: Int, h: Int): Bitmap {
        val bmp = Bitmap.createBitmap((w * dp).toInt(), (h * dp).toInt(), Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        val paper = color(colorHex)
        val m = 4 * dp // room for the shadow
        val (r, b) = Pair(bmp.width - m, bmp.height - m)
        val k = 20 * dp
        val strip = min(36 * dp, b * 0.3f)
        val fill = Paint(Paint.ANTI_ALIAS_FLAG)
        val sheet = Path().apply { moveTo(m, m); lineTo(r, m); lineTo(r, b - k); quadTo(r - k * 0.35f, b - k * 0.35f, r - k, b); lineTo(m, b); close() }
        fill.setShadowLayer(3 * dp, 0f, 1.5f * dp, 0x55000000)
        fill.color = paper
        c.drawPath(sheet, fill)
        fill.clearShadowLayer()
        fill.color = mix(paper, Color.BLACK, 0.055f)
        c.drawRect(m, m, r, m + strip, fill)
        fill.color = mix(paper, Color.WHITE, 0.45f)
        c.drawPath(Path().apply { moveTo(r, b - k); quadTo(r - k * 0.35f, b - k * 0.35f, r - k, b); quadTo(r - k * 0.85f, b - k * 0.85f, r, b - k); close() }, fill)
        val pad = 12 * dp
        drawText(c, text, textSize(fontSize, 25f), m + pad, m + strip + 6 * dp, r - m - 2 * pad, b - m - strip - 12 * dp, false)
        return bmp
    }

    /** A row in the list or the notification; `end` dp is left for the ✓ on the right. */
    fun row(text: String, colorHex: String, w: Int, h: Int, end: Int, size: Float = 20f, center: Boolean = true): Bitmap {
        val bmp = Bitmap.createBitmap(max(1, (w * dp).toInt()), max(1, (h * dp).toInt()), Bitmap.Config.ARGB_8888)
        val c = Canvas(bmp)
        c.drawRoundRect(RectF(0f, 0f, bmp.width.toFloat(), bmp.height.toFloat()), 14 * dp, 14 * dp, Paint(Paint.ANTI_ALIAS_FLAG).apply { color = color(colorHex) })
        drawText(c, text, textSize(12, size), 16 * dp, 6 * dp, bmp.width - (16 + max(end, 14)) * dp, bmp.height - 12 * dp, center)
        return bmp
    }

    companion object {
        const val INK = 0xFF2B2A28.toInt()
    }
}
