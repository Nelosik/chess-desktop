use crate::config::BoardTheme;

pub const REFRESH_CHESSIGMA_JS: &str = r#"
(() => {
  const btn = Array.from(document.querySelectorAll('button')).find(
    x => (x.textContent || '').trim() === 'Refresh'
  );
  if (btn) btn.click();
})();
"#;

pub const INIT_SCRIPT: &str = r#"
(() => {
  const host = location.hostname;
  const isChessCom = host.endsWith('chess.com');
  const isChessigma = host.endsWith('chessigma.com');
  const isAuthPage =
    (isChessCom && (location.pathname.startsWith('/login') || location.pathname.startsWith('/register'))) ||
    host.endsWith('accounts.google.com') ||
    host.endsWith('appleid.apple.com') ||
    host.endsWith('facebook.com');

  if (isAuthPage) {
    const mountExternalLogin = () => {
      if (document.getElementById('chess-rs-ext-login')) return;
      const btn = document.createElement('button');
      btn.id = 'chess-rs-ext-login';
      btn.type = 'button';
      btn.textContent = 'Open in External Browser';
      btn.style.cssText = 'position:fixed;right:20px;bottom:20px;z-index:2147483647;padding:10px 16px;border-radius:8px;border:1px solid #3a3631;background:#1c1a18;color:#efe9de;font-family:"Segoe UI",system-ui,sans-serif;font-size:13px;font-weight:500;cursor:pointer;box-shadow:0 4px 16px rgba(0,0,0,0.45);';
      btn.addEventListener('mouseenter', () => { btn.style.background = '#262421'; });
      btn.addEventListener('mouseleave', () => { btn.style.background = '#1c1a18'; });
      btn.addEventListener('click', () => {
        try { window.ipc.postMessage('open:external:' + location.href); } catch (_) {}
      });
      (document.body || document.documentElement).appendChild(btn);
    };
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', mountExternalLogin);
    } else {
      mountExternalLogin();
    }
  }

  if (isChessigma) {
    const SIGMA_CSS = `
      html, body {
        background-color: #161513 !important;
      }
      .csNavRail,
      .csNavBar,
      .csNavFlyout,
      .csNavSheet,
      .csFoot,
      [data-nav-sidebar="true"],
      button[aria-label="Collapse navigation"],
      button[aria-label="Expand navigation"],
      span:has(> button[aria-label="Collapse navigation"]),
      span:has(> button[aria-label="Expand navigation"]) {
        display: none !important;
      }
      .csRoot,
      .with-sidebar {
        padding-left: 0 !important;
        margin-left: 0 !important;
      }
    `;

    function injectSigmaCss() {
      if (document.getElementById('chess-rs-sigma-clean')) return;
      const style = document.createElement('style');
      style.id = 'chess-rs-sigma-clean';
      style.textContent = SIGMA_CSS;
      (document.head || document.documentElement).appendChild(style);
    }

    function isProtectedContainer(el) {
      if (!el || el === document.documentElement || el === document.body) return true;
      if (el.id === '__next' || el.id === 'root' || el.tagName === 'MAIN') return true;
      if (el.classList && el.classList.contains('csRoot')) return true;
      if (el.querySelector('main, .csRoot, canvas, cg-board, [class*="cg-wrap"]')) return true;
      const btns = el.querySelectorAll('button, a');
      for (const b of btns) {
        const t = (b.textContent || '').trim();
        if (t === 'Analyze' || t === 'View analysis' || t === 'Review' || t === 'Re-analyze') {
          return true;
        }
      }
      return false;
    }

    function hideBoundedBox(startEl, maxW, maxH, maxTextLen) {
      let cur = startEl;
      let best = null;
      for (let i = 0; i < 6 && cur && cur !== document.body; i++) {
        if (isProtectedContainer(cur)) break;
        const r = cur.getBoundingClientRect();
        const len = (cur.textContent || '').length;
        if (r.width <= maxW && r.height <= maxH && len <= maxTextLen) {
          best = cur;
        } else {
          break;
        }
        cur = cur.parentElement;
      }
      if (best) {
        best.style.setProperty('display', 'none', 'important');
      }
    }

    function sweepSigma() {
      document.querySelectorAll('div, section, aside').forEach(el => {
        if (el.style.display === 'none' || isProtectedContainer(el)) return;
        const cs = getComputedStyle(el);
        if (cs.position === 'fixed' || cs.position === 'sticky') {
          const r = el.getBoundingClientRect();
          const txt = el.textContent || '';
          if (r.height > 20 && r.height < 280 && (txt.includes('mobile app') || txt.includes('App Store') || txt.includes('Google Play'))) {
            el.style.setProperty('display', 'none', 'important');
          }
        }
      });

      document.querySelectorAll('div, section, header, a').forEach(el => {
        if (el.style.display === 'none' || isProtectedContainer(el)) return;
        const txt = el.textContent || '';
        if (txt.length < 360 && (txt.includes('ADVENT OF CHESSIGMA') || txt.includes('Lifetime Supercoach') || (txt.includes('Open gift') && txt.includes('Supercoach')))) {
          hideBoundedBox(el, window.innerWidth + 20, 200, 380);
        }
      });

      document.querySelectorAll('button, a, div').forEach(el => {
        if (el.style.display === 'none' || isProtectedContainer(el)) return;
        const txt = el.textContent || '';
        if (txt.length < 320 && (txt.includes('Unlock Supercoach') || txt.includes('Your coach reads your games'))) {
          hideBoundedBox(el, window.innerWidth + 20, 380, 520);
        }
      });

      document.querySelectorAll('img[src*="coach" i], img[alt*="coach" i], img[src*="frog" i], img[src*="supercoach" i]').forEach(img => {
        if (isProtectedContainer(img)) return;
        hideBoundedBox(img, window.innerWidth + 20, 260, 400);
      });

      document.querySelectorAll('div, section, article').forEach(el => {
        if (el.style.display === 'none' || isProtectedContainer(el)) return;
        const txt = el.textContent || '';
        if (txt.length < 1800 && (txt.includes('Same review, much less waiting') || (txt.includes('🔥') && txt.includes('🎉') && txt.includes('❤')))) {
          hideBoundedBox(el, 480, 720, 2200);
        }
      });
    }

    injectSigmaCss();
    let timer = null;
    function scheduleSigma() {
      if (timer) return;
      timer = setTimeout(() => {
        timer = null;
        injectSigmaCss();
        sweepSigma();
      }, 200);
    }

    document.addEventListener('DOMContentLoaded', () => {
      injectSigmaCss();
      sweepSigma();
      new MutationObserver(scheduleSigma).observe(document.documentElement, { childList: true, subtree: true });
    });
    window.addEventListener('load', sweepSigma);
    return;
  }

  if (!isChessCom) return;

  try {
    Object.defineProperty(window, 'adsbygoogle', { value: { push() {} }, writable: false });
    window.googletag = window.googletag || { cmd: [], display() {}, pubads() { return { refresh() {}, addEventListener() {} }; } };
  } catch (_) {}

  const ADBLOCK_CSS = `
    [id^="div-gpt-ad"],
    [id*="google_ads"],
    [id^="ad-"],
    [id$="-ad"],
    #sidebar-ad,
    #sb-ad,
    .sidebar-ad,
    .ad-wrapper,
    .ad-container,
    .ad-slot,
    .board-layout-ad,
    .layout-ad-column,
    .right-column-ad,
    .ad-banner-component,
    .banner-ad-component,
    .skyscraper-ad,
    .game-over-ad,
    .remove-ads-button,
    .upsell-banner,
    .upgrade-banner,
    .promo-banner-component,
    .layout-sidebar-banner,
    .home-promo-banner,
    .chess-banner-ad,
    [class*="ad-banner"],
    [class*="sidebar-ad"],
    [class*="remove-ads"],
    [data-ad],
    [data-ad-unit],
    [data-testid*="ad-"],
    [data-cy*="ad-"],
    [aria-label="Advertisement"],
    iframe[src*="doubleclick"],
    iframe[src*="googlesyndication"],
    iframe[src*="googleadservices"],
    iframe[src*="amazon-adsystem"],
    iframe[src*="adnxs"],
    iframe[src*="rubiconproject"],
    iframe[src*="pubmatic"],
    iframe[src*="criteo"],
    iframe[title*="Advertisement"],
    ins.adsbygoogle,
    a[href*="/membership?c=ad"],
    a[href*="remove-ads"],
    a[data-nav-link="upgrade"],
    a[data-nav-link="free-trial"],
    .nav-link-component[href*="/membership"],
    .nav-link-component[href*="/diamond"],
    #sb a[href*="/membership"],
    #sb a[href*="/diamond"],
    .upgrade-membership-button,
    .diamond-upsell-component,
    .membership-upsell-component,
    .game-over-upsell-component,
    .game-review-upsell-component,
    .coach-upsell-component,
    [class*="diamond-upsell"],
    [class*="trial-banner"],
    [data-cy*="upsell"],
    [data-cy*="upgrade"] {
      display: none !important;
      visibility: hidden !important;
      width: 0 !important;
      height: 0 !important;
      min-height: 0 !important;
      margin: 0 !important;
      padding: 0 !important;
      pointer-events: none !important;
    }

    .layout-with-ad,
    .base-layout.has-ad,
    .board-layout-main {
      --ad-width: 0px !important;
    }

    .chess-rs-sigma-btn {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 6px;
      height: 36px;
      padding: 0 14px;
      border-radius: 8px;
      border: 1px solid rgba(129, 182, 76, 0.45);
      background: #262421;
      color: #efe9de;
      font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
      font-size: 13px;
      font-weight: 500;
      cursor: pointer;
      margin-top: 8px;
      width: 100%;
      box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08);
      transition: background-color 140ms cubic-bezier(0.22, 1, 0.36, 1), border-color 140ms cubic-bezier(0.22, 1, 0.36, 1);
    }
    .chess-rs-sigma-btn:hover {
      background: #302d29;
      border-color: #81b64c;
    }
  `;

  function injectAdblockCss() {
    if (document.getElementById('chess-rs-adblock')) return;
    const style = document.createElement('style');
    style.id = 'chess-rs-adblock';
    style.textContent = ADBLOCK_CSS;
    (document.head || document.documentElement).appendChild(style);
  }

  function sweepAds() {
    document.querySelectorAll('a, button, span').forEach(el => {
      const txt = (el.textContent || '').trim();
      if (txt === 'Remove Ads' || txt === 'Usuń reklamy') {
        const box = el.closest('aside, section, [class*="ad"], [class*="banner"], [class*="sidebar"], div');
        if (box && box.offsetHeight > 40 && box.offsetHeight < 900 && !box.querySelector('wc-chess-board, chess-board')) {
          box.style.setProperty('display', 'none', 'important');
        }
      }
      if (txt === 'Upgrade' || txt === 'Free Trial' || txt === 'Start Free Trial' || txt === 'Try Diamond' || txt === 'Go Diamond') {
        const link = el.closest('a, button');
        if (link && !link.closest('.board-layout-controls')) {
          link.style.setProperty('display', 'none', 'important');
        }
      }
    });

    const gameOverEl = document.querySelector('.game-over-modal-content, .game-over-header-component, [data-cy="game-over-modal-review-button"]');
    if (gameOverEl && gameOverEl.offsetParent !== null) {
      const key = location.pathname + '|' + (gameOverEl.textContent || '').slice(0, 60);
      if (key !== window.__chessRsLastGameOver) {
        window.__chessRsLastGameOver = key;
        if (window.ipc) window.ipc.postMessage('game:finished');
      }
    }

    document.querySelectorAll('a[href*="salesforce"], a[href*="gambit"], img[alt*="Salesforce"], img[alt*="Gambit"]').forEach(el => {
      const box = el.closest('aside, section, [class*="banner"], [class*="promo"], [class*="ad"], div');
      if (box && !box.querySelector('wc-chess-board, chess-board')) {
        box.style.setProperty('display', 'none', 'important');
      }
    });

    document.querySelectorAll('a[href*="/analysis/game/"], button[class*="game-review"], .game-over-review-button-component, [data-cy="game-over-modal-review-button"]').forEach(btn => {
      const parent = btn.parentElement;
      if (!parent || parent.querySelector('.chess-rs-sigma-btn')) return;
      const sigma = document.createElement('button');
      sigma.type = 'button';
      sigma.className = 'chess-rs-sigma-btn';
      sigma.textContent = 'Analyze on Chessigma';
      sigma.addEventListener('click', (e) => {
        e.preventDefault();
        e.stopPropagation();
        if (window.ipc) window.ipc.postMessage('open:chessigma');
      });
      parent.appendChild(sigma);
    });
  }

  let lastSentUser = '';
  function detectUsername() {
    let found = '';

    try {
      if (window.context && window.context.user && window.context.user.username) {
        found = String(window.context.user.username);
      }
    } catch (_) {}

    if (!found) {
      const selectors = [
        '.home-user-info a[href*="/member/"]',
        '.nav-user-header a[href*="/member/"]',
        'a.nav-user-popover-username[href*="/member/"]',
        '#sb a[href*="/member/"]',
        '[data-test-element="user-tagline-username"]',
        'a[data-nav-link="profile"][href*="/member/"]'
      ];
      for (const sel of selectors) {
        const el = document.querySelector(sel);
        if (!el) continue;
        const href = el.getAttribute('href') || '';
        const m = href.match(/\/member\/([A-Za-z0-9_-]+)/);
        if (m && m[1]) {
          found = m[1];
          break;
        }
        const txt = (el.textContent || '').trim();
        if (txt && /^[A-Za-z0-9_-]{3,25}$/.test(txt)) {
          found = txt;
          break;
        }
      }
    }

    if (!found) {
      const attr = document.documentElement.getAttribute('data-username')
        || (document.body && document.body.getAttribute('data-username'))
        || '';
      if (attr && /^[A-Za-z0-9_-]{3,25}$/.test(attr)) found = attr;
    }

    if (found && found !== lastSentUser) {
      lastSentUser = found;
      if (window.ipc) window.ipc.postMessage('user:' + found);
    }
  }

  injectAdblockCss();

  let timer = null;
  function scheduleCheck() {
    if (timer) return;
    timer = setTimeout(() => {
      timer = null;
      injectAdblockCss();
      sweepAds();
      detectUsername();
    }, 250);
  }

  document.addEventListener('DOMContentLoaded', () => {
    injectAdblockCss();
    sweepAds();
    detectUsername();
    const obs = new MutationObserver(scheduleCheck);
    obs.observe(document.documentElement, { childList: true, subtree: true });
  });

  window.addEventListener('load', () => {
    sweepAds();
    detectUsername();
  });
})();
"#;

pub const HIDE_ELO_ON_JS: &str = r#"
(() => {
  if (!location.hostname.endsWith('chess.com')) return;
  let el = document.getElementById('chess-rs-hide-elo');
  if (!el) {
    el = document.createElement('style');
    el.id = 'chess-rs-hide-elo';
    el.textContent = `
      .user-tagline-rating,
      [data-cy="user-tagline-rating"],
      .player-rating,
      .rating-score-component,
      .rating-score-rating,
      .rating-score-change,
      .game-over-rating-component,
      .archive-tab-rating,
      .seek-graph-rating,
      .live-game-over-rating,
      [class*="rating-change"],
      [class*="user-rating"] {
        display: none !important;
      }
    `;
    (document.head || document.documentElement).appendChild(el);
  }
})();
"#;

pub const HIDE_ELO_OFF_JS: &str = r#"
(() => {
  const el = document.getElementById('chess-rs-hide-elo');
  if (el) el.remove();
})();
"#;

pub fn board_theme_js(theme: BoardTheme) -> String {
    if theme == BoardTheme::Default {
        return r#"(() => { const el = document.getElementById('chess-rs-board-theme'); if (el) el.remove(); })();"#.to_string();
    }

    let (light, dark, coord_light, coord_dark) = match theme {
        BoardTheme::Walnut => ("%23e8dcc4", "%238b6546", "#8b6546", "#e8dcc4"),
        BoardTheme::Slate => ("%23d8dce0", "%235c6875", "#5c6875", "#d8dce0"),
        BoardTheme::Sage => ("%23ecead8", "%23708e57", "#708e57", "#ecead8"),
        BoardTheme::Default => unreachable!(),
    };

    let svg = format!(
        "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8' shape-rendering='crispEdges'%3E\
        %3Crect width='8' height='8' fill='{light}'/%3E\
        %3Cg fill='{dark}'%3E\
        %3Crect x='1' y='0' width='1' height='1'/%3E%3Crect x='3' y='0' width='1' height='1'/%3E%3Crect x='5' y='0' width='1' height='1'/%3E%3Crect x='7' y='0' width='1' height='1'/%3E\
        %3Crect x='0' y='1' width='1' height='1'/%3E%3Crect x='2' y='1' width='1' height='1'/%3E%3Crect x='4' y='1' width='1' height='1'/%3E%3Crect x='6' y='1' width='1' height='1'/%3E\
        %3Crect x='1' y='2' width='1' height='1'/%3E%3Crect x='3' y='2' width='1' height='1'/%3E%3Crect x='5' y='2' width='1' height='1'/%3E%3Crect x='7' y='2' width='1' height='1'/%3E\
        %3Crect x='0' y='3' width='1' height='1'/%3E%3Crect x='2' y='3' width='1' height='1'/%3E%3Crect x='4' y='3' width='1' height='1'/%3E%3Crect x='6' y='3' width='1' height='1'/%3E\
        %3Crect x='1' y='4' width='1' height='1'/%3E%3Crect x='3' y='4' width='1' height='1'/%3E%3Crect x='5' y='4' width='1' height='1'/%3E%3Crect x='7' y='4' width='1' height='1'/%3E\
        %3Crect x='0' y='5' width='1' height='1'/%3E%3Crect x='2' y='5' width='1' height='1'/%3E%3Crect x='4' y='5' width='1' height='1'/%3E%3Crect x='6' y='5' width='1' height='1'/%3E\
        %3Crect x='1' y='6' width='1' height='1'/%3E%3Crect x='3' y='6' width='1' height='1'/%3E%3Crect x='5' y='6' width='1' height='1'/%3E%3Crect x='7' y='6' width='1' height='1'/%3E\
        %3Crect x='0' y='7' width='1' height='1'/%3E%3Crect x='2' y='7' width='1' height='1'/%3E%3Crect x='4' y='7' width='1' height='1'/%3E%3Crect x='6' y='7' width='1' height='1'/%3E\
        %3C/g%3E%3C/svg%3E"
    );

    format!(
        r#"(() => {{
  if (!location.hostname.endsWith('chess.com')) return;
  let el = document.getElementById('chess-rs-board-theme');
  if (!el) {{
    el = document.createElement('style');
    el.id = 'chess-rs-board-theme';
    (document.head || document.documentElement).appendChild(el);
  }}
  el.textContent = `
    wc-chess-board, chess-board, .board {{
      background-image: url("{svg}") !important;
      background-size: 100% 100% !important;
    }}
    wc-chess-board .coordinate-light, chess-board .coordinate-light {{
      fill: {coord_light} !important;
      color: {coord_light} !important;
    }}
    wc-chess-board .coordinate-dark, chess-board .coordinate-dark {{
      fill: {coord_dark} !important;
      color: {coord_dark} !important;
    }}
  `;
}})();"#,
        svg = svg,
        coord_light = coord_light,
        coord_dark = coord_dark
    )
}
