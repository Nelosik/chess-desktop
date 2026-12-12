use wry::WebView;

#[cfg(target_os = "windows")]
mod platform {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_2, ICoreWebView2_3, ICoreWebView2_8, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    };
    use webview2_com::{TrySuspendCompletedHandler, WebResourceRequestedEventHandler};
    use windows::Win32::System::WinRT::EventRegistrationToken;
    use windows_core::{w, Interface, HSTRING, PCWSTR};
    use wry::{MemoryUsageLevel, WebView, WebViewExtWindows};

    const BLOCKED_HOSTS: &[&str] = &[
        "*doubleclick.net*",
        "*googlesyndication.com*",
        "*googleadservices.com*",
        "*googletagmanager.com*",
        "*google-analytics.com*",
        "*googletagservices.com*",
        "*amazon-adsystem.com*",
        "*adnxs.com*",
        "*criteo.com*",
        "*criteo.net*",
        "*pubmatic.com*",
        "*rubiconproject.com*",
        "*taboola.com*",
        "*outbrain.com*",
        "*scorecardresearch.com*",
        "*quantserve.com*",
        "*facebook.net*",
        "*hotjar.com*",
        "*sentry.io*",
        "*braze.com*",
        "*branch.io*",
        "*adsrvr.org*",
        "*openx.net*",
        "*casalemedia.com*",
        "*smartadserver.com*",
        "*3lift.com*",
        "*bidswitch.net*",
        "*sharethrough.com*",
        "*prebid*",
    ];

    pub fn install_network_adblock(webview: &WebView) {
        unsafe {
            let controller = webview.controller();
            let Ok(core) = controller.CoreWebView2() else {
                return;
            };

            for pattern in BLOCKED_HOSTS {
                let wide = HSTRING::from(*pattern);
                let _ = core.AddWebResourceRequestedFilter(
                    PCWSTR(wide.as_ptr()),
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                );
            }

            let env = core
                .cast::<ICoreWebView2_2>()
                .ok()
                .and_then(|c2| c2.Environment().ok());

            let mut token = EventRegistrationToken::default();
            let handler = WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| {
                if let (Some(args), Some(env)) = (args, &env) {
                    if let Ok(resp) =
                        env.CreateWebResourceResponse(None, 204, w!("Blocked"), w!(""))
                    {
                        let _ = args.SetResponse(&resp);
                    }
                }
                Ok(())
            }));

            let _ = core.add_WebResourceRequested(&handler, &mut token);
        }
    }

    pub fn suspend(webview: &WebView) {
        unsafe {
            let controller = webview.controller();
            if let Ok(core) = controller.CoreWebView2() {
                if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                    let handler = TrySuspendCompletedHandler::create(Box::new(|_hr, _ok| Ok(())));
                    let _ = core3.TrySuspend(&handler);
                }
            }
        }
    }

    pub fn resume(webview: &WebView) {
        unsafe {
            let controller = webview.controller();
            if let Ok(core) = controller.CoreWebView2() {
                if let Ok(core3) = core.cast::<ICoreWebView2_3>() {
                    let _ = core3.Resume();
                }
            }
        }
    }

    pub fn set_muted(webview: &WebView, muted: bool) {
        unsafe {
            let controller = webview.controller();
            if let Ok(core) = controller.CoreWebView2() {
                if let Ok(core8) = core.cast::<ICoreWebView2_8>() {
                    let _ = core8.SetIsMuted(muted);
                }
            }
        }
    }

    pub fn set_memory_low(webview: &WebView) {
        let _ = webview.set_memory_usage_level(MemoryUsageLevel::Low);
    }

    pub fn set_memory_normal(webview: &WebView) {
        let _ = webview.set_memory_usage_level(MemoryUsageLevel::Normal);
    }
}

#[cfg(target_os = "linux")]
mod platform {
    use crate::config::data_dir;
    use webkit2gtk::{
        UserContentFilterStore, UserContentFilterStoreExt, UserContentManagerExt, WebViewExt,
    };
    use wry::{WebView, WebViewExtUnix};

    const BLOCKED_DOMAINS: &[&str] = &[
        "doubleclick\\.net",
        "googlesyndication\\.com",
        "googleadservices\\.com",
        "googletagmanager\\.com",
        "google-analytics\\.com",
        "googletagservices\\.com",
        "amazon-adsystem\\.com",
        "adnxs\\.com",
        "criteo\\.com",
        "criteo\\.net",
        "pubmatic\\.com",
        "rubiconproject\\.com",
        "taboola\\.com",
        "outbrain\\.com",
        "scorecardresearch\\.com",
        "quantserve\\.com",
        "facebook\\.net",
        "hotjar\\.com",
        "sentry\\.io",
        "braze\\.com",
        "branch\\.io",
        "adsrvr\\.org",
        "openx\\.net",
        "casalemedia\\.com",
        "smartadserver\\.com",
        "3lift\\.com",
        "bidswitch\\.net",
        "sharethrough\\.com",
        "prebid",
    ];

    pub fn install_network_adblock(webview: &WebView) {
        let wk = webview.webview();
        let Some(manager) = wk.user_content_manager() else {
            return;
        };

        let store_dir = data_dir().join("content_filters");
        let _ = std::fs::create_dir_all(&store_dir);
        let store = UserContentFilterStore::new(&store_dir.to_string_lossy());

        let mut rules = String::from("[");
        for (idx, pattern) in BLOCKED_DOMAINS.iter().enumerate() {
            if idx > 0 {
                rules.push(',');
            }
            rules.push_str(&format!(
                "{{\"trigger\":{{\"url-filter\":\".*{pattern}.*\"}},\"action\":{{\"type\":\"block\"}}}}"
            ));
        }
        rules.push(']');

        let bytes = gtk::glib::Bytes::from(rules.as_bytes());
        store.save(
            "chess-adblock",
            &bytes,
            None::<&gtk::gio::Cancellable>,
            move |res| {
                if let Ok(filter) = res {
                    manager.add_filter(&filter);
                }
            },
        );
    }

    pub fn suspend(_webview: &WebView) {}

    pub fn resume(_webview: &WebView) {}

    pub fn set_muted(webview: &WebView, muted: bool) {
        webview.webview().set_is_muted(muted);
    }

    pub fn set_memory_low(_webview: &WebView) {}

    pub fn set_memory_normal(_webview: &WebView) {}
}

pub fn install_network_adblock(webview: &WebView) {
    platform::install_network_adblock(webview);
}

pub fn suspend(webview: &WebView) {
    platform::suspend(webview);
}

pub fn resume(webview: &WebView) {
    platform::resume(webview);
}

pub fn set_muted(webview: &WebView, muted: bool) {
    platform::set_muted(webview, muted);
}

pub fn set_memory_low(webview: &WebView) {
    platform::set_memory_low(webview);
}

pub fn set_memory_normal(webview: &WebView) {
    platform::set_memory_normal(webview);
}
