package com.vk.localmusic;

import android.app.Activity;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

/** Настройки в стиле веб-интерфейса VK: светлый фон, белые карточки, синий акцент. */
public class SettingsActivity extends Activity {
    private static final int REQ_BUNDLE = 1;

    private static final int BG = Color.parseColor("#EDEEF0");
    private static final int CARD = Color.WHITE;
    private static final int TEXT = Color.BLACK;
    private static final int TEXT2 = Color.parseColor("#818C99");
    private static final int ACCENT = Color.parseColor("#2688EB");
    private static final int FIELD = Color.parseColor("#F2F3F5");
    private static final int DANGER = Color.parseColor("#E64646");

    private EditText hostEdit;
    private EditText portEdit;
    private EditText localPortEdit;
    private EditText keyEdit;
    private TextView browserUrlView;
    private TextView status;
    private TextView keyStatus;
    private TextView cacheStatus;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Prefs.ensureDefaults(this);
        Prefs prefs = new Prefs(this);

        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(BG);
        scroll.setFillViewport(true);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setPadding(dp(16), dp(12), dp(16), dp(24));
        scroll.addView(root);

        // Шапка
        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        TextView back = new TextView(this);
        back.setText("\u2039");
        back.setTextSize(30);
        back.setTextColor(ACCENT);
        back.setPadding(dp(4), 0, dp(12), 0);
        back.setOnClickListener(v -> finish());
        header.addView(back);
        TextView title = new TextView(this);
        title.setText("Настройки");
        title.setTextSize(22);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        title.setTextColor(TEXT);
        header.addView(title);
        root.addView(header, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(52)));

        root.addView(sectionLabel("СЕРВЕР"));
        LinearLayout serverCard = card();
        hostEdit = field("IP или домен ПК", prefs.host(), InputType.TYPE_CLASS_TEXT);
        serverCard.addView(fieldLabel("Адрес сервера"));
        serverCard.addView(hostEdit, lp());
        serverCard.addView(space(10));
        portEdit = field("8443", String.valueOf(prefs.port()), InputType.TYPE_CLASS_NUMBER);
        serverCard.addView(fieldLabel("Порт"));
        serverCard.addView(portEdit, lp());
        serverCard.addView(space(14));
        Button save = primaryButton("Сохранить");
        save.setOnClickListener(v -> { if (saveServer()) toastInActivity("Сохранено"); });
        serverCard.addView(save, lp());
        serverCard.addView(space(8));
        LinearLayout checkRow = new LinearLayout(this);
        checkRow.setOrientation(LinearLayout.HORIZONTAL);
        Button checkTls = secondaryButton("Проверить TLS");
        Button checkFull = secondaryButton("Проверить всё");
        LinearLayout.LayoutParams half = new LinearLayout.LayoutParams(0, dp(42), 1f);
        half.rightMargin = dp(4);
        checkRow.addView(checkTls, half);
        LinearLayout.LayoutParams half2 = new LinearLayout.LayoutParams(0, dp(42), 1f);
        half2.leftMargin = dp(4);
        checkRow.addView(checkFull, half2);
        serverCard.addView(checkRow, lp());
        status = new TextView(this);
        status.setTextSize(13);
        status.setTextColor(TEXT2);
        status.setPadding(0, dp(10), 0, 0);
        serverCard.addView(status, lp());
        root.addView(serverCard, lp());

        checkTls.setOnClickListener(v -> {
            if (!saveServer()) return;
            status.setText("Проверка TLS…");
            new Thread(() -> {
                String res = Tunnel.checkTls(getApplicationContext());
                runOnUiThread(() -> status.setText(res));
            }).start();
        });
        checkFull.setOnClickListener(v -> {
            if (!saveServer()) return;
            status.setText("Проверка подключения…");
            new Thread(() -> {
                String res = Tunnel.checkFull(getApplicationContext());
                runOnUiThread(() -> status.setText(res));
            }).start();
        });

        root.addView(space(14));
        root.addView(sectionLabel("АДРЕС В БРАУЗЕРЕ (НА ПК)"));
        LinearLayout browserCard = card();
        browserUrlView = new TextView(this);
        browserUrlView.setTextSize(17);
        browserUrlView.setTypeface(Typeface.DEFAULT_BOLD);
        browserUrlView.setTextColor(ACCENT);
        browserUrlView.setText(prefs.browserUrl());
        browserCard.addView(browserUrlView, lp());
        browserCard.addView(smallNote("Откройте этот адрес в браузере на компьютере, где запущен сервер.\nТолько для этого ПК: локальный порт сервера из его окна."), lp());
        browserCard.addView(space(10));
        browserCard.addView(fieldLabel("Локальный порт (как в окне сервера)"));
        localPortEdit = field("8080", String.valueOf(prefs.localPort()), InputType.TYPE_CLASS_NUMBER);
        browserCard.addView(localPortEdit, lp());
        browserCard.addView(space(8));
        Button saveLocal = secondaryButton("Применить порт");
        saveLocal.setOnClickListener(v -> {
            try {
                int lp = Integer.parseInt(localPortEdit.getText().toString().trim());
                if (lp <= 0 || lp > 65535) throw new NumberFormatException();
                prefs.saveLocalPort(lp);
                browserUrlView.setText(prefs.browserUrl());
                toastInActivity("Адрес в браузере обновлён");
            } catch (Exception e) {
                toastInActivity("Некорректный порт (1–65535)");
            }
        });
        browserCard.addView(saveLocal, lp());
        root.addView(browserCard, lp());

        root.addView(space(14));
        root.addView(sectionLabel("ДОСТУП: КЛЮЧ И СЕРТИФИКАТЫ"));
        LinearLayout accessCard = card();
        keyStatus = smallNote("");
        accessCard.addView(keyStatus, lp());
        accessCard.addView(space(10));
        TextView keyLabel = smallNote("Ключ доступа (любой текст — такой же, как в окне сервера «Ключ доступа для Android…»):");
        accessCard.addView(keyLabel, lp());
        accessCard.addView(space(6));
        keyEdit = keyField();
        keyEdit.setText(prefs.effectiveKeyText());
        accessCard.addView(keyEdit, lp());
        accessCard.addView(space(8));
        Button saveKey = secondaryButton("Сохранить ключ");
        saveKey.setOnClickListener(v -> {
            try {
                prefs.setKeyText(keyEdit.getText().toString());
                keyEdit.setText(prefs.effectiveKeyText());
                refreshKeyStatus();
                toastInActivity("Ключ сохранён");
            } catch (Exception e) {
                toastInActivity("Ошибка: " + e.getMessage());
            }
        });
        accessCard.addView(saveKey, lp());
        accessCard.addView(space(8));
        Button loadBundle = secondaryButton("Загрузить файл доступа");
        loadBundle.setOnClickListener(v -> pickFile(REQ_BUNDLE, new String[]{"text/plain", "*/*"}));
        accessCard.addView(loadBundle, lp());
        accessCard.addView(space(8));
        Button resetAll = secondaryButton("Сбросить на встроенные");
        resetAll.setTextColor(DANGER);
        resetAll.setOnClickListener(v -> {
            prefs.resetAllAccess();
            refreshKeyStatus();
            toastInActivity("Используются встроенные ключ и сертификаты");
        });
        accessCard.addView(resetAll, lp());
        TextView accessHint = smallNote("Один файл client-bundle.txt содержит ключ доступа, CA и сертификат клиента. Если вы сменили ключ здесь — укажите его же в окне сервера «Ключ доступа для Android…».");
        accessHint.setPadding(0, dp(10), 0, 0);
        accessCard.addView(accessHint, lp());
        root.addView(accessCard, lp());

        root.addView(space(14));
        root.addView(sectionLabel("КЭШ"));
        LinearLayout cacheCard = card();
        cacheStatus = smallNote("");
        cacheCard.addView(cacheStatus, lp());
        cacheCard.addView(space(10));
        Button clearCache = secondaryButton("Очистить кэш треков");
        clearCache.setTextColor(DANGER);
        clearCache.setOnClickListener(v -> {
            new CacheStore(getApplicationContext()).clearTracks();
            refreshCacheStatus();
            toastInActivity("Кэш треков очищен");
        });
        cacheCard.addView(clearCache, lp());
        TextView hint = smallNote("Прослушанные треки сохраняются на телефоне и играют без связи с ПК, пока вы не очистите кэш.");
        hint.setPadding(0, dp(10), 0, 0);
        cacheCard.addView(hint, lp());
        root.addView(cacheCard, lp());

        scroll.setFitsSystemWindows(true);
        setContentView(scroll);
        refreshKeyStatus();
        refreshCacheStatus();
    }

    private boolean saveServer() {
        String host = hostEdit.getText().toString().trim();
        int port;
        try {
            port = Integer.parseInt(portEdit.getText().toString().trim());
        } catch (Exception e) {
            status.setText("Некорректный порт");
            status.setTextColor(DANGER);
            return false;
        }
        if (port <= 0 || port > 65535) {
            status.setText("Порт должен быть в диапазоне 1–65535");
            status.setTextColor(DANGER);
            return false;
        }
        if (host.isEmpty()) {
            status.setText("Укажите адрес сервера");
            status.setTextColor(DANGER);
            return false;
        }
        // Простейшая проверка: убираем схему и путь, если пользователь вставил URL.
        if (host.startsWith("https://")) host = host.substring(8);
        if (host.startsWith("http://")) host = host.substring(7);
        int slash = host.indexOf('/');
        if (slash >= 0) host = host.substring(0, slash);
        int colon = host.lastIndexOf(':');
        if (colon > 0 && host.indexOf(']') < colon) {
            try {
                int p2 = Integer.parseInt(host.substring(colon + 1));
                port = p2;
                host = host.substring(0, colon);
            } catch (Exception ignored) { }
        }
        hostEdit.setText(host);
        portEdit.setText(String.valueOf(port));
        new Prefs(this).saveServer(host, port);
        status.setTextColor(TEXT2);
        return true;
    }

    private void refreshKeyStatus() {
        Prefs p = new Prefs(this);
        if (p.hasCustomAccess()) {
            keyStatus.setText("Используются сохранённые в приложении ключ доступа и сертификаты.");
        } else {
            keyStatus.setText("Используются встроенные ключ доступа и сертификаты приложения.");
        }
        keyStatus.setTextColor(TEXT2);
        if (keyEdit != null) {
            keyEdit.setText(p.effectiveKeyText());
        }
    }

    /** Многострочное поле для текстового ключа доступа (3–5 строк). */
    private EditText keyField() {
        EditText e = new EditText(this);
        e.setHint("Вставьте или введите ключ доступа");
        e.setHintTextColor(Color.parseColor("#A5ADB8"));
        e.setTextColor(TEXT);
        e.setTextSize(15);
        e.setTypeface(android.graphics.Typeface.MONOSPACE);
        e.setInputType(android.text.InputType.TYPE_CLASS_TEXT
                | android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE
                | android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
        e.setSingleLine(false);
        e.setMinLines(3);
        e.setMaxLines(5);
        e.setGravity(android.view.Gravity.TOP | android.view.Gravity.START);
        e.setPadding(dp(12), dp(10), dp(12), dp(10));
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(FIELD);
        bg.setCornerRadius(dp(8));
        e.setBackground(bg);
        return e;
    }

    private void refreshCertStatus() {
        refreshKeyStatus();
    }

    private void refreshCacheStatus() {
        long bytes = new CacheStore(getApplicationContext()).totalBytes();
        cacheStatus.setText("Занято в кэше: " + CacheStore.humanSize(bytes));
        cacheStatus.setTextColor(TEXT2);
    }

    private void pickFile(int req, String[] mime) {
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        i.addCategory(Intent.CATEGORY_OPENABLE);
        i.setType("*/*");
        i.putExtra(Intent.EXTRA_MIME_TYPES, mime);
        try {
            startActivityForResult(i, req);
        } catch (Exception e) {
            toastInActivity("Нет файлового менеджера: " + e.getMessage());
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (resultCode != RESULT_OK || data == null) return;
        Uri uri = data.getData();
        if (uri == null) return;
        Prefs p = new Prefs(this);
        try {
            if (requestCode == REQ_BUNDLE) {
                p.importBundle(readAll(uri));
                refreshKeyStatus();
                toastInActivity("Файл доступа сохранён в хранилище приложения");
            }
        } catch (Exception e) {
            toastInActivity("Ошибка: " + e.getMessage());
        }
    }

    private byte[] readAll(Uri uri) throws Exception {
        try (java.io.InputStream in = getContentResolver().openInputStream(uri)) {
            if (in == null) throw new IllegalArgumentException("Не удалось открыть файл");
            java.io.ByteArrayOutputStream bos = new java.io.ByteArrayOutputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) > 0) bos.write(buf, 0, n);
            return bos.toByteArray();
        }
    }

    // ---------- VK-стиль ----------

    private TextView sectionLabel(String text) {
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextSize(11);
        t.setTextColor(TEXT2);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setPadding(dp(4), 0, 0, dp(6));
        return t;
    }

    private LinearLayout card() {
        LinearLayout c = new LinearLayout(this);
        c.setOrientation(LinearLayout.VERTICAL);
        c.setPadding(dp(14), dp(14), dp(14), dp(14));
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(CARD);
        bg.setCornerRadius(dp(12));
        c.setBackground(bg);
        return c;
    }

    private TextView fieldLabel(String text) {
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextSize(12);
        t.setTextColor(TEXT2);
        t.setPadding(dp(2), 0, 0, dp(4));
        return t;
    }

    private EditText field(String hint, String value, int inputType) {
        EditText e = new EditText(this);
        e.setText(value);
        e.setHint(hint);
        e.setHintTextColor(Color.parseColor("#A5ADB8"));
        e.setTextColor(TEXT);
        e.setTextSize(16);
        e.setInputType(inputType);
        e.setSingleLine(true);
        e.setPadding(dp(12), 0, dp(12), 0);
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(FIELD);
        bg.setCornerRadius(dp(8));
        e.setBackground(bg);
        e.setHeight(dp(44));
        return e;
    }

    private Button primaryButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextSize(15);
        b.setTextColor(Color.WHITE);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(ACCENT);
        bg.setCornerRadius(dp(8));
        b.setBackground(bg);
        b.setHeight(dp(42));
        return b;
    }

    private Button secondaryButton(String text) {
        Button b = new Button(this);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextSize(14);
        b.setTextColor(ACCENT);
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(FIELD);
        bg.setCornerRadius(dp(8));
        b.setBackground(bg);
        b.setHeight(dp(42));
        return b;
    }

    private TextView smallNote(String text) {
        TextView t = new TextView(this);
        t.setText(text);
        t.setTextSize(13);
        t.setTextColor(TEXT2);
        t.setLineSpacing(0, 1.15f);
        return t;
    }

    private LinearLayout.LayoutParams lp() {
        return new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
    }

    private View space(int dp) {
        View v = new View(this);
        v.setLayoutParams(new LinearLayout.LayoutParams(1, dp(dp)));
        return v;
    }

    private void toastInActivity(String msg) {
        Toast.makeText(this, msg, Toast.LENGTH_SHORT).show();
    }

    private int dp(int v) { return Math.round(v * getResources().getDisplayMetrics().density); }
}
