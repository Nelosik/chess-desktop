use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardTheme {
    Default,
    Walnut,
    Slate,
    Sage,
}

impl BoardTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Walnut => "walnut",
            Self::Slate => "slate",
            Self::Sage => "sage",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Walnut => "Walnut",
            Self::Slate => "Slate",
            Self::Sage => "Sage",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value.trim() {
            "walnut" => Self::Walnut,
            "slate" => Self::Slate,
            "sage" => Self::Sage,
            _ => Self::Default,
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Default => Self::Walnut,
            Self::Walnut => Self::Slate,
            Self::Slate => Self::Sage,
            Self::Sage => Self::Default,
        }
    }

    pub fn swatch_colors(self) -> ((u8, u8, u8), (u8, u8, u8)) {
        match self {
            Self::Default => ((235, 236, 208), (115, 149, 82)),
            Self::Walnut => ((232, 220, 196), (139, 101, 70)),
            Self::Slate => ((216, 220, 224), (92, 104, 117)),
            Self::Sage => ((236, 234, 216), (112, 142, 87)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
    pub muted: bool,
    pub hide_elo: bool,
    pub board_theme: BoardTheme,
    pub username: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 1360,
            height: 860,
            maximized: false,
            muted: false,
            hide_elo: false,
            board_theme: BoardTheme::Default,
            username: String::new(),
        }
    }
}

#[cfg(target_os = "windows")]
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("chess_rs");
    let _ = fs::create_dir_all(&dir);
    dir
}

#[cfg(not(target_os = "windows"))]
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("chess_rs");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn config_path() -> PathBuf {
    data_dir().join("config.ini")
}

impl AppConfig {
    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Ok(raw) = fs::read_to_string(config_path()) else {
            cfg.save();
            return cfg;
        };

        for line in raw.lines() {
            let line = line.trim();
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let val = val.trim();
            match key.trim() {
                "x" => cfg.x = val.parse().ok(),
                "y" => cfg.y = val.parse().ok(),
                "width" => {
                    if let Ok(w) = val.parse::<u32>() {
                        cfg.width = w.clamp(760, 7680);
                    }
                }
                "height" => {
                    if let Ok(h) = val.parse::<u32>() {
                        cfg.height = h.clamp(520, 4320);
                    }
                }
                "maximized" => cfg.maximized = val == "true",
                "muted" => cfg.muted = val == "true",
                "hide_elo" => cfg.hide_elo = val == "true",
                "board_theme" => cfg.board_theme = BoardTheme::parse(val),
                "username" => cfg.username = val.to_string(),
                _ => {}
            }
        }

        cfg
    }

    pub fn save(&self) {
        let mut out = String::with_capacity(200);
        if let Some(x) = self.x {
            out.push_str(&format!("x={x}\n"));
        }
        if let Some(y) = self.y {
            out.push_str(&format!("y={y}\n"));
        }
        out.push_str(&format!("width={}\n", self.width));
        out.push_str(&format!("height={}\n", self.height));
        out.push_str(&format!("maximized={}\n", self.maximized));
        out.push_str(&format!("muted={}\n", self.muted));
        out.push_str(&format!("hide_elo={}\n", self.hide_elo));
        out.push_str(&format!("board_theme={}\n", self.board_theme.as_str()));
        out.push_str(&format!("username={}\n", self.username));
        let _ = fs::write(config_path(), out);
    }
}
