use windows::Win32::Foundation::RECT;

pub const BAR_HEIGHT_LOGICAL: f64 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveRoute {
    Home,
    Analysis,
    Openings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlebarAction {
    Drag,
    Minimize,
    Maximize,
    Close,
    Back,
    Forward,
    Reload,
    NavHome,
    HomeReset,
    NavAnalysis,
    AnalysisReset,
    NavOpenings,
    OpeningsReset,
    CycleBoardTheme,
    ToggleElo,
    ToggleMute,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HitId {
    None,
    Drag,
    Back,
    Forward,
    Reload,
    Home,
    Analysis,
    Openings,
    BoardTheme,
    HideElo,
    Mute,
    Minimize,
    Maximize,
    Close,
}

pub struct HitBox {
    pub id: HitId,
    pub rect: RECT,
}

pub fn compute_hitboxes(width: i32, height: i32, scale: f64, out: &mut Vec<HitBox>) {
    out.clear();
    let s = |v: f64| (v * scale).round() as i32;

    let mut x = s(12.0);
    let brand_w = s(74.0);
    out.push(HitBox {
        id: HitId::Drag,
        rect: RECT {
            left: 0,
            top: 0,
            right: x + brand_w,
            bottom: height,
        },
    });
    x += brand_w + s(16.0);

    let top = (height - s(28.0)) / 2;
    let bottom = top + s(28.0);
    let sq = s(28.0);
    let gap = s(4.0);

    for id in [HitId::Back, HitId::Forward, HitId::Reload] {
        out.push(HitBox {
            id,
            rect: RECT {
                left: x,
                top,
                right: x + sq,
                bottom,
            },
        });
        x += sq + gap;
    }

    x += s(14.0);
    let home_w = s(64.0);
    out.push(HitBox {
        id: HitId::Home,
        rect: RECT {
            left: x,
            top,
            right: x + home_w,
            bottom,
        },
    });
    x += home_w + gap;

    let analysis_w = s(78.0);
    out.push(HitBox {
        id: HitId::Analysis,
        rect: RECT {
            left: x,
            top,
            right: x + analysis_w,
            bottom,
        },
    });
    x += analysis_w + gap;

    let openings_w = s(84.0);
    out.push(HitBox {
        id: HitId::Openings,
        rect: RECT {
            left: x,
            top,
            right: x + openings_w,
            bottom,
        },
    });
    let left_end = x + openings_w;

    let win_w = s(44.0);
    let close_l = width - win_w;
    let max_l = close_l - win_w;
    let min_l = max_l - win_w;

    out.push(HitBox {
        id: HitId::Minimize,
        rect: RECT {
            left: min_l,
            top: 0,
            right: max_l,
            bottom: height,
        },
    });
    out.push(HitBox {
        id: HitId::Maximize,
        rect: RECT {
            left: max_l,
            top: 0,
            right: close_l,
            bottom: height,
        },
    });
    out.push(HitBox {
        id: HitId::Close,
        rect: RECT {
            left: close_l,
            top: 0,
            right: width,
            bottom: height,
        },
    });

    let mut rx = min_l - s(16.0);
    rx -= sq;
    out.push(HitBox {
        id: HitId::Mute,
        rect: RECT {
            left: rx,
            top,
            right: rx + sq,
            bottom,
        },
    });
    rx -= gap;

    let elo_w = s(68.0);
    rx -= elo_w;
    out.push(HitBox {
        id: HitId::HideElo,
        rect: RECT {
            left: rx,
            top,
            right: rx + elo_w,
            bottom,
        },
    });
    rx -= gap;

    let theme_w = s(86.0);
    rx -= theme_w;
    out.push(HitBox {
        id: HitId::BoardTheme,
        rect: RECT {
            left: rx,
            top,
            right: rx + theme_w,
            bottom,
        },
    });

    if rx > left_end {
        out.push(HitBox {
            id: HitId::Drag,
            rect: RECT {
                left: left_end,
                top: 0,
                right: rx,
                bottom: height,
            },
        });
    }
}

pub fn hit_test(hitboxes: &[HitBox], px: i32, py: i32) -> HitId {
    for hb in hitboxes {
        if px >= hb.rect.left && px < hb.rect.right && py >= hb.rect.top && py < hb.rect.bottom {
            return hb.id;
        }
    }
    HitId::None
}
