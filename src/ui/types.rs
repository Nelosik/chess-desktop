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
