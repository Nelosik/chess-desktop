package com.nelosik.chess;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.Gravity;
import android.view.View;
import android.webkit.CookieManager;
import android.webkit.JavascriptInterface;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.widget.LinearLayout;

public final class MainActivity extends Activity implements BottomBarView.Listener {
    private static final String CHESSCOM_HOME = "https://www.chess.com/home";
    private static final String CHESSIGMA_OPENINGS = "https://www.chessigma.com/openings";

    private enum SigmaSection { GAMES, OPENINGS }

    private AppPrefs prefs;
    private WebView homeView;
    private WebView sigmaView;
    private View loadBar;
    private BottomBarView bottomBar;
    private final Handler mainHandler = new Handler(Looper.getMainLooper());

    private boolean showingSigma = false;
    private boolean sigmaInitialized = false;
    private SigmaSection sigmaSection = SigmaSection.GAMES;
    private String sigmaLoadedUser = "";

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        prefs = new AppPrefs(this);

        float dp = getResources().getDisplayMetrics().density;

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(0xFF302E2B);

        FrameLayout contentFrame = new FrameLayout(this);
        LinearLayout.LayoutParams frameParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            0,
            1f
        );
        root.addView(contentFrame, frameParams);

        homeView = createWebView(0xFF302E2B, true);
        sigmaView = createWebView(0xFF161513, false);
        sigmaView.setVisibility(View.GONE);

        FrameLayout.LayoutParams match = new FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            FrameLayout.LayoutParams.MATCH_PARENT,
            Gravity.TOP
        );
        contentFrame.addView(homeView, match);
        contentFrame.addView(sigmaView, match);

        loadBar = new View(this);
        loadBar.setBackgroundColor(0xFF81B64C);
        loadBar.setVisibility(View.GONE);
        FrameLayout.LayoutParams barLoadParams = new FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            Math.max(2, Math.round(2f * dp)),
            Gravity.TOP
        );
        contentFrame.addView(loadBar, barLoadParams);

        bottomBar = new BottomBarView(this, this);
        bottomBar.setBoardTheme(prefs.getBoardTheme());
        bottomBar.setHideElo(prefs.isHideElo());
        LinearLayout.LayoutParams barParams = new LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            Math.round(52f * dp)
        );
        root.addView(bottomBar, barParams);

        setContentView(root);

        homeView.loadUrl(CHESSCOM_HOME);
    }

    @SuppressLint("SetJavaScriptEnabled")
    private WebView createWebView(int bgColor, boolean isHome) {
        WebView wv = new WebView(this);
        wv.setBackgroundColor(bgColor);
        WebSettings s = wv.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        s.setDatabaseEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false);
        s.setLoadWithOverviewMode(true);
        s.setUseWideViewPort(true);
        s.setCacheMode(WebSettings.LOAD_DEFAULT);
        String ua = s.getUserAgentString();
        if (ua != null) {
            s.setUserAgentString(ua.replace("; wv)", ")").replace("Version/4.0 ", ""));
        }

        CookieManager.getInstance().setAcceptCookie(true);
        CookieManager.getInstance().setAcceptThirdPartyCookies(wv, true);

        if (isHome) {
            wv.addJavascriptInterface(new JsBridge(), "ChessBridge");
        }

        wv.setWebChromeClient(new WebChromeClient() {
            @Override
            public void onProgressChanged(WebView view, int newProgress) {
                boolean active = (isHome && !showingSigma) || (!isHome && showingSigma);
                if (!active || loadBar == null) return;
                if (newProgress >= 95) {
                    loadBar.setVisibility(View.GONE);
                } else {
                    loadBar.setVisibility(View.VISIBLE);
                    loadBar.setPivotX(0f);
                    loadBar.setScaleX(Math.max(0.05f, newProgress / 100f));
                }
            }
        });
        wv.setWebViewClient(new WebViewClient() {
            @Override
            public WebResourceResponse shouldInterceptRequest(WebView view, WebResourceRequest request) {
                WebResourceResponse blocked = NetworkBlocker.maybeBlock(request.getUrl());
                if (blocked != null) return blocked;
                return super.shouldInterceptRequest(view, request);
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                super.onPageFinished(view, url);
                view.evaluateJavascript(PageScripts.CLEANUP_SCRIPT, null);
                if (isHome) {
                    if (prefs.isHideElo()) {
                        view.evaluateJavascript(PageScripts.HIDE_ELO_ON_JS, null);
                    }
                    BoardTheme theme = prefs.getBoardTheme();
                    if (theme != BoardTheme.DEFAULT) {
                        view.evaluateJavascript(PageScripts.boardThemeJs(theme), null);
                    }
                }
            }
        });

        return wv;
    }

    private String chessigmaGamesUrl(String username) {
        String u = username == null ? "" : username.trim();
        if (u.isEmpty()) return "https://www.chessigma.com/";
        return "https://www.chessigma.com/games?username=" + u;
    }

    private void showHome(boolean reset) {
        if (showingSigma) {
            sigmaView.setVisibility(View.GONE);
            homeView.setVisibility(View.VISIBLE);
            showingSigma = false;
            loadBar.setVisibility(View.GONE);
        }
        if (reset) {
            homeView.loadUrl(CHESSCOM_HOME);
        }
        bottomBar.setActiveRoute(BottomBarView.Route.HOME);
    }

    private void showSigma(SigmaSection section, boolean forceReload) {
        boolean needsNav = !sigmaInitialized || forceReload || sigmaSection != section;
        sigmaSection = section;

        if (!showingSigma) {
            homeView.setVisibility(View.GONE);
            sigmaView.setVisibility(View.VISIBLE);
            showingSigma = true;
            loadBar.setVisibility(View.GONE);
        }

        if (needsNav) {
            sigmaInitialized = true;
            if (section == SigmaSection.GAMES) {
                sigmaLoadedUser = prefs.getUsername();
                sigmaView.loadUrl(chessigmaGamesUrl(sigmaLoadedUser));
            } else {
                sigmaView.loadUrl(CHESSIGMA_OPENINGS);
            }
        } else if (section == SigmaSection.GAMES && !prefs.getUsername().isEmpty() && !prefs.getUsername().equals(sigmaLoadedUser)) {
            sigmaLoadedUser = prefs.getUsername();
            sigmaView.loadUrl(chessigmaGamesUrl(sigmaLoadedUser));
        } else {
            sigmaView.evaluateJavascript(PageScripts.CLEANUP_SCRIPT, null);
        }

        bottomBar.setActiveRoute(
            section == SigmaSection.GAMES ? BottomBarView.Route.ANALYSIS : BottomBarView.Route.OPENINGS
        );
    }

    @Override
    public void onHome(boolean reset) {
        showHome(reset);
    }

    @Override
    public void onAnalysis(boolean reset) {
        showSigma(SigmaSection.GAMES, reset);
    }

    @Override
    public void onOpenings(boolean reset) {
        showSigma(SigmaSection.OPENINGS, reset);
    }

    @Override
    public void onCycleBoard() {
        BoardTheme next = prefs.getBoardTheme().next();
        prefs.setBoardTheme(next);
        bottomBar.setBoardTheme(next);
        homeView.evaluateJavascript(PageScripts.boardThemeJs(next), null);
    }

    @Override
    public void onToggleElo() {
        boolean next = !prefs.isHideElo();
        prefs.setHideElo(next);
        bottomBar.setHideElo(next);
        homeView.evaluateJavascript(next ? PageScripts.HIDE_ELO_ON_JS : PageScripts.HIDE_ELO_OFF_JS, null);
    }

    @Override
    public void onBackPressed() {
        WebView active = showingSigma ? sigmaView : homeView;
        if (active != null && active.canGoBack()) {
            active.goBack();
            return;
        }
        super.onBackPressed();
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (homeView != null) homeView.onPause();
        if (sigmaView != null) sigmaView.onPause();
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (homeView != null) homeView.onResume();
        if (sigmaView != null) sigmaView.onResume();
    }

    private final class JsBridge {
        @JavascriptInterface
        public void onUsername(String raw) {
            if (raw == null) return;
            String clean = raw.replaceAll("[^A-Za-z0-9_-]", "");
            if (clean.isEmpty()) return;
            mainHandler.post(() -> {
                if (!clean.equals(prefs.getUsername())) {
                    prefs.setUsername(clean);
                    if (sigmaSection == SigmaSection.GAMES && !clean.equals(sigmaLoadedUser)) {
                        sigmaLoadedUser = clean;
                        sigmaView.loadUrl(chessigmaGamesUrl(clean));
                    }
                }
            });
        }

        @JavascriptInterface
        public void openChessigma() {
            mainHandler.post(() -> {
                showSigma(SigmaSection.GAMES, false);
                sigmaView.evaluateJavascript(PageScripts.REFRESH_CHESSIGMA_JS, null);
            });
        }

        @JavascriptInterface
        public void onGameFinished() {
            mainHandler.post(() -> {
                if (sigmaInitialized && sigmaSection == SigmaSection.GAMES) {
                    sigmaView.evaluateJavascript(PageScripts.REFRESH_CHESSIGMA_JS, null);
                }
            });
        }

        @JavascriptInterface
        public void openExternal(String url) {
            if (url == null || (!url.startsWith("https://") && !url.startsWith("http://"))) return;
            mainHandler.post(() -> {
                try {
                    startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
                } catch (Exception ignored) {
                }
            });
        }
    }
}
