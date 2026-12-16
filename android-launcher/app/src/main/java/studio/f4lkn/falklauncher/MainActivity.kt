package studio.f4lkn.falklauncher

import android.app.AlertDialog
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.BitmapDrawable
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.Drawable
import android.net.Uri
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
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.view.WindowCompat
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainActivity : ComponentActivity() {
    private data class Palette(
        val name: String,
        val background: Int,
        val surface: Int,
        val foreground: Int,
        val muted: Int,
        val accent: Int
    )

    private val palettes = listOf(
        Palette("Grayman", Color.rgb(16, 19, 22), Color.rgb(25, 30, 34),
            Color.rgb(222, 232, 234), Color.rgb(132, 151, 157), Color.rgb(114, 199, 212)),
        Palette("OLED", Color.BLACK, Color.rgb(18, 20, 23),
            Color.rgb(238, 242, 244), Color.rgb(125, 139, 145), Color.rgb(100, 210, 190)),
        Palette("Frost", Color.rgb(18, 27, 38), Color.rgb(29, 43, 58),
            Color.rgb(225, 237, 248), Color.rgb(145, 169, 190), Color.rgb(126, 183, 255)),
        Palette("Amber", Color.rgb(25, 20, 16), Color.rgb(39, 30, 23),
            Color.rgb(241, 225, 204), Color.rgb(166, 143, 119), Color.rgb(232, 166, 91))
    )
    private var palette = palettes.first()
    private val background get() = palette.background
    private val surface get() = palette.surface
    private val foreground get() = palette.foreground
    private val muted get() = palette.muted
    private val accent get() = palette.accent
    private lateinit var rootView: LinearLayout
    private var wallpaperUri: Uri? = null

    private val wallpaperPicker = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            try {
                contentResolver.takePersistableUriPermission(
                    uri, Intent.FLAG_GRANT_READ_URI_PERMISSION
                )
                wallpaperUri = uri
                getSharedPreferences("launcher", MODE_PRIVATE).edit()
                    .putString("wallpaper_uri", uri.toString())
                    .apply()
                applyWallpaper()
            } catch (_: SecurityException) {
                // Keep the current wallpaper if persistent access is denied.
            }
        }
    }
    private val handler = Handler(Looper.getMainLooper())
    private lateinit var appContainer: LinearLayout
    private lateinit var favoritesContainer: LinearLayout
    private lateinit var recentContainer: LinearLayout
    private lateinit var searchBackCallback: OnBackPressedCallback
    private val recentPackages = mutableListOf<String>()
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

        val preferences = getSharedPreferences("launcher", MODE_PRIVATE)
        preferences.getStringSet("favorites", emptySet())?.let { favorites.addAll(it) }
        recentPackages.addAll(preferences.getString("recent_apps", "").orEmpty().split('\n').filter { it.isNotBlank() }.take(8))
        palette = palettes.firstOrNull {
            it.name == preferences.getString("theme", "Grayman")
        } ?: palettes.first()
        wallpaperUri = preferences.getString("wallpaper_uri", null)?.let(Uri::parse)
        window.statusBarColor = background
        window.navigationBarColor = background

        buildInterface()
        searchBackCallback = object : OnBackPressedCallback(false) {
            override fun handleOnBackPressed() {
                search.text?.clear()
                search.clearFocus()
            }
        }
        onBackPressedDispatcher.addCallback(this, searchBackCallback)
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
        rootView = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(22), dp(28), dp(22), dp(12))
            setBackgroundColor(this@MainActivity.background)
        }
        val root = rootView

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

        val customizationRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        customizationRow.addView(actionButton("THEME: ${palette.name}") {
            showThemePicker()
        }, LinearLayout.LayoutParams(0, dp(42), 1f).apply { marginEnd = dp(8) })
        customizationRow.addView(actionButton("WALLPAPER") {
            wallpaperPicker.launch(arrayOf("image/*"))
        }.apply {
            setOnLongClickListener {
                clearWallpaper()
                true
            }
            contentDescription = "Choose wallpaper. Long press to reset wallpaper"
        }, LinearLayout.LayoutParams(0, dp(42), 1f))
        root.addView(customizationRow, matchWrap())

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

        root.addView(label("RECENTLY OPENED", 10f, muted, true).apply {
            letterSpacing = 0.14f
            setPadding(0, dp(16), 0, dp(10))
        }, matchWrap())
        val recentScroll = HorizontalScrollView(this).apply {
            isHorizontalScrollBarEnabled = false
            contentDescription = "Recently opened applications"
            layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(62))
        }
        recentContainer = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        recentScroll.addView(recentContainer)
        root.addView(recentScroll)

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
        applyWallpaper()

        search.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {
                searchBackCallback.isEnabled = !s.isNullOrEmpty()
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
        recentContainer.removeAllViews()

        recentPackages.mapNotNull { pkg -> apps.firstOrNull { it.packageName == pkg } }.forEach { app ->
            val item = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER
                setPadding(dp(8), dp(4), dp(8), dp(4))
                isClickable = true
                isFocusable = true
                contentDescription = "Reopen ${app.label}"
                setOnClickListener { launch(app) }
                setOnLongClickListener {
                    recentPackages.remove(app.packageName)
                    saveRecentApps()
                    renderApps(search.text?.toString().orEmpty())
                    true
                }
            }
            item.addView(ImageView(this).apply {
                setImageDrawable(app.icon)
                scaleType = ImageView.ScaleType.FIT_CENTER
                contentDescription = null
            }, LinearLayout.LayoutParams(dp(30), dp(30)))
            item.addView(label(app.label, 9f, foreground, false).apply {
                maxLines = 1
                maxWidth = dp(76)
                gravity = Gravity.CENTER
            })
            recentContainer.addView(item, LinearLayout.LayoutParams(dp(82), dp(58)))
        }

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
            setBackgroundColor(Color.TRANSPARENT)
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
            recentPackages.remove(app.packageName)
            recentPackages.add(0, app.packageName)
            while (recentPackages.size > 8) recentPackages.removeAt(recentPackages.lastIndex)
            saveRecentApps()
            renderApps(search.text?.toString().orEmpty())
        } catch (_: Exception) {
            // A disabled or unavailable activity should not crash the home screen.
        }
    }

    private fun saveRecentApps() {
        getSharedPreferences("launcher", MODE_PRIVATE).edit()
            .putString("recent_apps", recentPackages.joinToString("\n"))
            .apply()
    }

    private fun showThemePicker() {
        val names = palettes.map { it.name }.toTypedArray()
        val selected = palettes.indexOfFirst { it.name == palette.name }.coerceAtLeast(0)
        AlertDialog.Builder(this)
            .setTitle("Choose launcher theme")
            .setSingleChoiceItems(names, selected) { dialog, which ->
                palette = palettes[which]
                getSharedPreferences("launcher", MODE_PRIVATE).edit()
                    .putString("theme", palette.name)
                    .apply()
                dialog.dismiss()
                recreate()
            }
            .setNegativeButton("Cancel", null)
            .show()
    }

    private fun clearWallpaper() {
        wallpaperUri = null
        getSharedPreferences("launcher", MODE_PRIVATE).edit()
            .remove("wallpaper_uri")
            .apply()
        applyWallpaper()
    }

    private fun applyWallpaper() {
        if (!::rootView.isInitialized) return
        val uri = wallpaperUri
        if (uri == null) {
            rootView.background = ColorDrawable(background)
            return
        }
        try {
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            contentResolver.openInputStream(uri)?.use {
                BitmapFactory.decodeStream(it, null, bounds)
            }
            val targetWidth = resources.displayMetrics.widthPixels.coerceAtLeast(1)
            val targetHeight = resources.displayMetrics.heightPixels.coerceAtLeast(1)
            var sample = 1
            while (bounds.outWidth / (sample * 2) >= targetWidth &&
                bounds.outHeight / (sample * 2) >= targetHeight
            ) {
                sample *= 2
            }
            val options = BitmapFactory.Options().apply { inSampleSize = sample }
            val bitmap = contentResolver.openInputStream(uri)?.use {
                BitmapFactory.decodeStream(it, null, options)
            }
            if (bitmap != null) {
                rootView.background = BitmapDrawable(resources, bitmap).apply {
                    gravity = Gravity.FILL
                    alpha = 92
                }
            } else {
                rootView.background = ColorDrawable(background)
            }
        } catch (_: Exception) {
            rootView.background = ColorDrawable(background)
        }
    }

    private fun actionButton(text: String, action: () -> Unit): TextView =
        TextView(this).apply {
            this.text = text
            textSize = 10f
            letterSpacing = 0.08f
            gravity = Gravity.CENTER
            setTextColor(accent)
            setBackgroundColor(surface)
            isClickable = true
            isFocusable = true
            setOnClickListener { action() }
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
