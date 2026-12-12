package com.nelosik.chess;

public enum BoardTheme {
    DEFAULT("default", "Board", 0xFFEBECD0, 0xFF739552),
    WALNUT("walnut", "Walnut", 0xFFE8DCC4, 0xFF8B6546),
    SLATE("slate", "Slate", 0xFFD8DCE0, 0xFF5C6875),
    SAGE("sage", "Sage", 0xFFECEAD8, 0xFF708E57);

    public final String key;
    public final String label;
    public final int lightColor;
    public final int darkColor;

    BoardTheme(String key, String label, int lightColor, int darkColor) {
        this.key = key;
        this.label = label;
        this.lightColor = lightColor;
        this.darkColor = darkColor;
    }

    public static BoardTheme fromKey(String key) {
        if ("walnut".equals(key)) return WALNUT;
        if ("slate".equals(key)) return SLATE;
        if ("sage".equals(key)) return SAGE;
        return DEFAULT;
    }

    public BoardTheme next() {
        switch (this) {
            case DEFAULT: return WALNUT;
            case WALNUT: return SLATE;
            case SLATE: return SAGE;
            default: return DEFAULT;
        }
    }
}
