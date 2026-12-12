package com.nelosik.chess;

import android.net.Uri;
import android.webkit.WebResourceResponse;
import java.io.ByteArrayInputStream;

public final class NetworkBlocker {
    private static final String[] BLOCKED = new String[] {
        "doubleclick.net",
        "googlesyndication.com",
        "googleadservices.com",
        "googletagmanager.com",
        "google-analytics.com",
        "googletagservices.com",
        "amazon-adsystem.com",
        "adnxs.com",
        "criteo.com",
        "criteo.net",
        "pubmatic.com",
        "rubiconproject.com",
        "taboola.com",
        "outbrain.com",
        "scorecardresearch.com",
        "quantserve.com",
        "facebook.net",
        "hotjar.com",
        "sentry.io",
        "braze.com",
        "branch.io",
        "adsrvr.org",
        "openx.net",
        "casalemedia.com",
        "smartadserver.com",
        "3lift.com",
        "bidswitch.net",
        "sharethrough.com",
        "prebid"
    };

    public static WebResourceResponse maybeBlock(Uri uri) {
        if (uri == null) return null;
        String raw = uri.toString().toLowerCase();
        for (String token : BLOCKED) {
            if (raw.contains(token)) {
                return new WebResourceResponse(
                    "text/plain",
                    "utf-8",
                    204,
                    "Blocked",
                    null,
                    new ByteArrayInputStream(new byte[0])
                );
            }
        }
        return null;
    }
}
