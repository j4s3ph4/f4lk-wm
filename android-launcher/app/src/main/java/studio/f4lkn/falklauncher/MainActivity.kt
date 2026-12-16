package studio.f4lkn.falklauncher

import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.Drawable
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.Editable
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.core.view.WindowCompat
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainActivity : Activity() {
    private val background = Color.rgb(16, 19, 22)
    private val surface = Color.rgb(25, 30, 34)
    private val foreground = Color.rgb(222, 232, 234)
    private val muted = Color.rgb(132, 151, 157)
    private val accent = Color.rgb(114, 199, 212)
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var appContainer: LinearLayout
    private lateinit var favoritesContainer: LinearLayout
    private lateinit var search: EditText
    private lateinit var dateLabel: TextView
    private var apps: List<LauncherApp> = emptyList()
    private val favorites = linkedSetOf<String>()

    private data class LauncherApp(
        val label: String,
        val packageName: String,
        val icon: Drawable
    )

    private val clockTick = object : Runnable {
        override fun run() {
            updateClockAndDate()
            handler.postDelayed(this, 30_000L)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        WindowCompat.setDecorFitsSystemWindows(window, true)
        window.statusBarColor = background
        window.navigationBarColor = background

        getSharedPreferences("launcher", MODE_PRIVATE)
            .getStringSet("favorites", emptySet())
            ?.let { favorites.addAll(it) }

        buildInterface()
        loadApps()
        renderApps("")
        handler.post(clockTick)
    }

    override fun onResume() {
        super.onResume()
        if (::appContainer.isInitialized) {
            updateClockAndDate()
            loadApps()
            renderApps(search.text?.toString().orEmpty())
        }
    }

    @Deprecated("Back clears launcher search instead of closing the home screen")
    override fun onBackPressed() {
        if (::search.isInitialized && search.text.isNotEmpty()) {
            search.text.clear()
        }
    }

    override fun onDestroy() {
        handler.removeCallbacks(clockTick)
        super.onDestroy()
    }

    private fun updateClockAndDate() {
        findViewById<TextView>(CLOCK_ID)?.text =
            SimpleDateFormat("HH:mm", Locale.getDefault()).format(Date())
        if (::dateLabel.isInitialized) {
            dateLabel.text = SimpleDateFormat(
                "EEEE, dd MMMM",
                Locale.getDefault()
            ).format(Date()).uppercase(Locale.getDefault())
        }
    }

    private fun buildInterface() {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(22), dp(28), dp(22), dp(12))
            setBackgroundColor(this@MainActivity.background)
        }

        val brand = label("f4lk-wm  /  WIRED", 12f, accent, true)
        brand.letterSpacing = 0.16f
        root.addView(brand, matchWrap())

        val clock = label("--:--", 52f, foreground, false).apply {
            id = CLOCK_ID
            contentDescription = "Current time"
            setPadding(0, dp(12), 0, 0)
            typeface = Typeface.create("sans-serif-light", Typeface.NORMAL)
        }
        root.addView(clock, matchWrap())

        dateLabel = label("", 11f, muted, true).apply {
            setPadding(0, 0, 0, dp(22))
        }
        root.addView(dateLabel, matchWrap())
        updateClockAndDate()

        search = EditText(this).apply {
            hint = "Search applications"
            setSingleLine(true)
            textSize = 14f
            setTextColor(this@MainActivity.foreground)
            setHintTextColor(muted)
            setPadding(dp(14), dp(10), dp(14), dp(10))
            setBackgroundColor(surface)
            backgroundTintList = null
            contentDescription = "Search installed applications"
        }
        root.addView(search, LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, dp(48)
        ))

        root.addView(label("FAVORITES", 10f, muted, true).apply {
            letterSpacing = 0.14f
            setPadding(0, dp(22), 0, dp(10))
        }, matchWrap())

        val favoritesScroll = HorizontalScrollView(this).apply {
            isHorizontalScrollBarEnabled = false
            isVerticalScrollBarEnabled = false
            contentDescription = "Favorite applications"
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(68)
            )
        }
        favoritesContainer = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        favoritesScroll.addView(favoritesContainer)
        root.addView(favoritesScroll)

        root.addView(label("ALL APPLICATIONS", 10f, muted, true).apply {
            letterSpacing = 0.14f
            setPadding(0, dp(18), 0, dp(10))
        }, matchWrap())

        val listScroll = ScrollView(this).apply {
            isVerticalScrollBarEnabled = false
            contentDescription = "Installed applications"
            layoutParams = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f
            )
        }
        appContainer = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        listScroll.addView(appContainer)
        root.addView(listScroll)

        root.addView(label("f4lkN STUDIOS  •  PRIVATE BY DEFAULT", 9f, muted, true).apply {
            gravity = Gravity.CENTER
            setPadding(0, dp(10), 0, 0)
        }, matchWrap())

        setContentView(root)

        search.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {
                renderApps(s?.toString().orEmpty())
            }
            override fun afterTextChanged(s: Editable?) = Unit
        })
    }

    @Suppress("DEPRECATION")
    private fun loadApps() {
        val launcherIntent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        apps = packageManager.queryIntentActivities(launcherIntent, PackageManager.MATCH_ALL)
            .asSequence()
            .filter { it.activityInfo.packageName != packageName }
            .mapNotNull { info ->
                val activityInfo = info.activityInfo ?: return@mapNotNull null
                LauncherApp(
                    label = info.loadLabel(packageManager)?.toString() ?: activityInfo.packageName,
                    packageName = activityInfo.packageName,
                    icon = info.loadIcon(packageManager)
                )
            }
            .distinctBy { it.packageName }
            .sortedBy { it.label.lowercase(Locale.getDefault()) }
            .toList()
    }

    private fun renderApps(query: String) {
        if (!::appContainer.isInitialized) return
        appContainer.removeAllViews()
        favoritesContainer.removeAllViews()

        val favoriteApps = apps.filter { it.packageName in favorites }
        favoriteApps.forEach { app ->
            val item = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(dp(10), dp(7), dp(12), dp(7))
                setBackgroundColor(surface)
                isClickable = true
                isFocusable = true
                contentDescription = "Launch ${app.label}. Long press to remove from favorites"
                setOnClickListener { launch(app) }
                setOnLongClickListener {
                    toggleFavorite(app)
                    true
                }
            }
            val icon = ImageView(this).apply {
                setImageDrawable(app.icon)
                scaleType = ImageView.ScaleType.FIT_CENTER
                contentDescription = null
            }
            item.addView(icon, LinearLayout.LayoutParams(dp(28), dp(28)))
            item.addView(label(app.label, 11f, foreground, true).apply {
                setPadding(dp(7), 0, 0, 0)
                maxLines = 1
            })
            favoritesContainer.addView(item, LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(44)
            ).apply { marginEnd = dp(8) })
        }

        val filtered = apps.filter { it.label.contains(query.trim(), ignoreCase = true) }
        if (filtered.isEmpty()) {
            appContainer.addView(label("No applications found", 13f, muted, false).apply {
                setPadding(0, dp(18), 0, dp(18))
            })
        } else {
            filtered.forEach { app -> appContainer.addView(appRow(app)) }
        }
    }

    private fun appRow(app: LauncherApp): View {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(10), dp(8), dp(10), dp(8))
            setBackgroundColor(this@MainActivity.background)
            isClickable = true
            isFocusable = true
            contentDescription = "Launch ${app.label}. Long press to toggle favorite"
            setOnClickListener { launch(app) }
            setOnLongClickListener {
                toggleFavorite(app)
                true
            }
        }
        val icon = ImageView(this).apply {
            setImageDrawable(app.icon)
            scaleType = ImageView.ScaleType.FIT_CENTER
            contentDescription = null
        }
        row.addView(icon, LinearLayout.LayoutParams(dp(38), dp(38)))
        row.addView(label(app.label, 14f, foreground, false).apply {
            setPadding(dp(14), 0, 0, 0)
        }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        row.addView(label(if (app.packageName in favorites) "★" else "＋", 16f, accent, true))
        return row
    }

    private fun toggleFavorite(app: LauncherApp) {
        if (!favorites.add(app.packageName)) favorites.remove(app.packageName)
        getSharedPreferences("launcher", MODE_PRIVATE).edit()
            .putStringSet("favorites", favorites.toSet())
            .apply()
        renderApps(search.text?.toString().orEmpty())
    }

    private fun launch(app: LauncherApp) {
        val intent = packageManager.getLaunchIntentForPackage(app.packageName) ?: return
        try {
            startActivity(intent)
        } catch (_: Exception) {
            // A disabled or unavailable activity should not crash the home screen.
        }
    }

    private fun label(text: String, size: Float, color: Int, bold: Boolean): TextView =
        TextView(this).apply {
            this.text = text
            textSize = size
            setTextColor(color)
            typeface = if (bold) Typeface.create("sans-serif-medium", Typeface.NORMAL)
                else Typeface.create("sans-serif", Typeface.NORMAL)
        }

    private fun matchWrap() = LinearLayout.LayoutParams(
        ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT
    )

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()

    companion object {
        private const val CLOCK_ID = 0xF41A
    }
}
