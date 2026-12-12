use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_2, ICoreWebView2_3, ICoreWebView2_8, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
};
use webview2_com::{TrySuspendCompletedHandler, WebResourceRequestedEventHandler};
use windows::Win32::System::WinRT::EventRegistrationToken;
use windows_core::{w, Interface, HSTRING, PCWSTR};
use wry::{WebView, WebViewExtWindows};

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
                if let Ok(resp) = env.CreateWebResourceResponse(None, 204, w!("Blocked"), w!("")) {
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
