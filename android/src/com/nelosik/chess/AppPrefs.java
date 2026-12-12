package com.nelosik.chess;

import android.content.Context;
import android.content.SharedPreferences;

public final class AppPrefs {
    private static final String NAME = "chess_prefs";
    private final SharedPreferences prefs;

    public AppPrefs(Context ctx) {
        this.prefs = ctx.getSharedPreferences(NAME, Context.MODE_PRIVATE);
    }

    public String getUsername() {
        return prefs.getString("username", "");
    }

    public void setUsername(String username) {
        prefs.edit().putString("username", username).apply();
    }

    public boolean isHideElo() {
        return prefs.getBoolean("hide_elo", false);
    }

    public void setHideElo(boolean hide) {
        prefs.edit().putBoolean("hide_elo", hide).apply();
    }

    public BoardTheme getBoardTheme() {
        return BoardTheme.fromKey(prefs.getString("board_theme", "default"));
    }

    public void setBoardTheme(BoardTheme theme) {
        prefs.edit().putString("board_theme", theme.key).apply();
    }
}
