package com.vk.localmusic;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.util.Log;
import android.os.Handler;
import android.os.Looper;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.webkit.ConsoleMessage;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.widget.TextView;
import android.widget.Toast;

/** Главный экран: WebView с привычным веб-интерфейсом через локальный прокси. */
public class MainActivity extends Activity {
    private WebView web;
    private LocalProxy proxy;
    private View offlineBar;
    private String loadedHostPort = "";

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        requestWindowFeature(Window.FEATURE_NO_TITLE);
        getWindow().setStatusBarColor(Color.parseColor("#FFFFFF"));

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(Color.WHITE);

        web = new WebView(this);
        web.setBackgroundColor(Color.WHITE);
        WebSettings ws = web.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setMediaPlaybackRequiresUserGesture(false);
        ws.setAllowFileAccess(false);
        ws.setAllowContentAccess(false);
        ws.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        ws.setUserAgentString(ws.getUserAgentString() + " VKMusicClient/1.0");
        ws.setCacheMode(WebSettings.LOAD_DEFAULT);
        web.addJavascriptInterface(new Object() {
            @android.webkit.JavascriptInterface
            public void settings() {
                runOnUiThread(() -> startActivity(new Intent(MainActivity.this, SettingsActivity.class)));
            }
        }, "Android");
        web.setWebViewClient(new WebViewClient() {
            @Override
            public void onPageFinished(WebView view, String url) {
                syncOfflineBar();
            }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onConsoleMessage(ConsoleMessage m) {
                return true;
            }
        });
        root.addView(web, new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        // Полоса у правого края исключена из системного жеста «назад», чтобы свайп от края открывал панель поиска/перехода.
        if (android.os.Build.VERSION.SDK_INT >= 29) {
            web.addOnLayoutChangeListener((v, l, t, r, b, ol, ot, orr, ob) -> {
                int w = r - l, h = b - t;
                if (w > 0 && h > 0) {
                    v.setSystemGestureExclusionRects(java.util.Collections.singletonList(
                        new android.graphics.Rect(w - dp(28), 0, w, h)));
                }
            });
        }

        // Плашка «нет связи», когда адрес сервера не задан.
        FrameLayout.LayoutParams olp = new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP);
        olp.topMargin = dp(64);
        TextView bar = new TextView(this);
        bar.setBackgroundColor(Color.parseColor("#FFF4E5"));
        bar.setTextColor(Color.parseColor("#7A4F01"));
        bar.setTextSize(14);
        bar.setPadding(dp(14), dp(10), dp(14), dp(10));
        bar.setText("Сервер не указан. Нажмите ⚙ и впишите адрес и порт ПК.");
        bar.setVisibility(View.GONE);
        bar.setOnClickListener(v -> startActivity(new Intent(MainActivity.this, SettingsActivity.class)));
        offlineBar = bar;
        root.addView(bar, olp);

        Prefs.ensureDefaults(this);
        root.setFitsSystemWindows(true);
        root.setOnApplyWindowInsetsListener((v, insets) -> {
            int top = insets.getSystemWindowInsetTop();
            int bottom = insets.getSystemWindowInsetBottom();
            v.setPadding(0, top, 0, bottom);
            return insets;
        });
        setContentView(root);
        startProxyAndLoad();
    }

    private void startProxyAndLoad() {
        new Thread(() -> {
            try {
                if (proxy == null) {
                    proxy = new LocalProxy(getApplicationContext());
                    int port = proxy.start();
                    String hp = new Prefs(this).host() + ":" + new Prefs(this).port();
                    loadedHostPort = hp;
                    runOnUiThread(() -> {
                        web.loadUrl("http://127.0.0.1:" + port + "/");
                        syncOfflineBar();
                    });
                }
            } catch (Exception e) {
                runOnUiThread(() -> Toast.makeText(this, "Не удалось запустить прокси: " + e.getMessage(), Toast.LENGTH_LONG).show());
            }
        }, "vkml-start").start();
    }

    private void syncOfflineBar() {
        if (offlineBar == null) return;
        Prefs p = new Prefs(this);
        boolean missing = p.host().isEmpty();
        offlineBar.setVisibility(View.GONE);
    }

    @Override
    protected void onResume() {
        super.onResume();
        syncOfflineBar();
        String hp = new Prefs(this).host() + ":" + new Prefs(this).port();
        if (web != null && !loadedHostPort.isEmpty() && !hp.equals(loadedHostPort) && proxy != null) {
            loadedHostPort = hp;
            web.reload();
        }
    }

    @Override
    public void onBackPressed() {
        if (web == null) { super.onBackPressed(); return; }
        // Сначала даём странице шанс закрыть полноэкранную панель/меню (window.vkmlBack).
        web.evaluateJavascript("(window.vkmlBack && window.vkmlBack()) ? '1' : '0'", value -> {
            if ("\"1\"".equals(value)) return;
            if (web.canGoBack()) web.goBack(); else super.onBackPressed();
        });
    }

    @Override
    protected void onDestroy() {
        try { if (web != null) { web.stopLoading(); web.destroy(); } } catch (Exception ignored) { }
        if (proxy != null) proxy.stop();
        super.onDestroy();
    }

    private int dp(int v) { return Math.round(v * getResources().getDisplayMetrics().density); }
}
