package com.nelosik.chess;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.View;

public final class BottomBarView extends View {
    public enum Route { HOME, ANALYSIS, OPENINGS }

    public interface Listener {
        void onHome(boolean reset);
        void onAnalysis(boolean reset);
        void onOpenings(boolean reset);
        void onCycleBoard();
        void onToggleElo();
    }

    private final Listener listener;
    private final float dp;
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint textPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF[] rects = new RectF[5];

    private Route activeRoute = Route.HOME;
    private BoardTheme boardTheme = BoardTheme.DEFAULT;
    private boolean hideElo = false;
    private int lastTapIdx = -1;
    private long lastTapMs = 0L;

    public BottomBarView(Context ctx, Listener listener) {
        super(ctx);
        this.listener = listener;
        this.dp = ctx.getResources().getDisplayMetrics().density;
        for (int i = 0; i < rects.length; i++) {
            rects[i] = new RectF();
        }
        textPaint.setTextSize(12.5f * dp);
        textPaint.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
    }

    public void setActiveRoute(Route route) {
        this.activeRoute = route;
        invalidate();
    }

    public void setBoardTheme(BoardTheme theme) {
        this.boardTheme = theme;
        invalidate();
    }

    public void setHideElo(boolean hide) {
        this.hideElo = hide;
        invalidate();
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldw, int oldh) {
        super.onSizeChanged(w, h, oldw, oldh);
        float padX = 8f * dp;
        float padY = 8f * dp;
        float gap = 6f * dp;
        float usable = Math.max(1f, w - padX * 2f - gap * 4f);
        float[] weights = new float[] { 1.05f, 1.15f, 1.2f, 0.95f, 0.95f };
        float sum = 5.3f;
        float x = padX;
        for (int i = 0; i < 5; i++) {
            float cw = usable * (weights[i] / sum);
            rects[i].set(x, padY, x + cw, h - padY);
            x += cw + gap;
        }
    }

    @Override
    protected void onDraw(Canvas canvas) {
        int w = getWidth();
        int h = getHeight();

        paint.setStyle(Paint.Style.FILL);
        paint.setColor(0xFF1C1A18);
        canvas.drawRect(0, 0, w, h, paint);

        paint.setColor(0xFF2F2C28);
        canvas.drawRect(0, 0, w, Math.max(1f, dp), paint);

        float rad = 8f * dp;
        String[] labels = new String[] { "Home", "Analysis", "Openings", boardTheme.label, "Hide ELO" };

        for (int i = 0; i < 5; i++) {
            RectF r = rects[i];
            boolean isNav = i < 3;
            boolean active = (i == 0 && activeRoute == Route.HOME)
                || (i == 1 && activeRoute == Route.ANALYSIS)
                || (i == 2 && activeRoute == Route.OPENINGS)
                || (i == 3 && boardTheme != BoardTheme.DEFAULT)
                || (i == 4 && hideElo);

            if (active) {
                paint.setColor(0xFF262421);
                canvas.drawRoundRect(r, rad, rad, paint);
                paint.setColor(0x18FFFFFF);
                canvas.drawRect(r.left + rad, r.top, r.right - rad, r.top + Math.max(1f, dp), paint);
            }

            float cy = r.centerY();
            if (i == 3) {
                float sw = 5f * dp;
                float textW = textPaint.measureText(labels[i]);
                float totalW = sw * 2f + 5f * dp + textW;
                float sx = r.centerX() - totalW * 0.5f;
                float sy = cy - sw;
                paint.setColor(boardTheme.lightColor);
                canvas.drawRect(sx, sy, sx + sw, sy + sw, paint);
                canvas.drawRect(sx + sw, sy + sw, sx + sw * 2f, sy + sw * 2f, paint);
                paint.setColor(boardTheme.darkColor);
                canvas.drawRect(sx + sw, sy, sx + sw * 2f, sy + sw, paint);
                canvas.drawRect(sx, sy + sw, sx + sw, sy + sw * 2f, paint);

                textPaint.setColor(active ? 0xFFEFE9DE : 0xFF8A847A);
                textPaint.setTextAlign(Paint.Align.LEFT);
                Paint.FontMetrics fm = textPaint.getFontMetrics();
                float ty = cy - (fm.ascent + fm.descent) * 0.5f;
                canvas.drawText(labels[i], sx + sw * 2f + 5f * dp, ty, textPaint);
            } else {
                textPaint.setColor(active ? 0xFFEFE9DE : (isNav ? 0xFFAAA398 : 0xFF8A847A));
                Paint.FontMetrics fm = textPaint.getFontMetrics();
                float ty = cy - (fm.ascent + fm.descent) * 0.5f;

                if (isNav && active) {
                    float dotR = 2.6f * dp;
                    float textW = textPaint.measureText(labels[i]);
                    float totalW = dotR * 2f + 5f * dp + textW;
                    float startX = r.centerX() - totalW * 0.5f;
                    paint.setColor(0xFF81B64C);
                    canvas.drawCircle(startX + dotR, cy, dotR, paint);
                    textPaint.setTextAlign(Paint.Align.LEFT);
                    canvas.drawText(labels[i], startX + dotR * 2f + 5f * dp, ty, textPaint);
                } else {
                    textPaint.setTextAlign(Paint.Align.CENTER);
                    canvas.drawText(labels[i], r.centerX(), ty, textPaint);
                }
            }
        }
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        if (event.getAction() != MotionEvent.ACTION_UP) {
            return true;
        }
        float x = event.getX();
        float y = event.getY();
        int idx = -1;
        for (int i = 0; i < rects.length; i++) {
            if (x >= rects[i].left && x <= rects[i].right && y >= 0 && y <= getHeight()) {
                idx = i;
                break;
            }
        }
        if (idx < 0) return true;

        long now = SystemClock.uptimeMillis();
        boolean isDouble = (idx == lastTapIdx) && (now - lastTapMs < 360L);
        lastTapIdx = idx;
        lastTapMs = now;

        switch (idx) {
            case 0: listener.onHome(isDouble); break;
            case 1: listener.onAnalysis(isDouble); break;
            case 2: listener.onOpenings(isDouble); break;
            case 3: listener.onCycleBoard(); break;
            case 4: listener.onToggleElo(); break;
            default: break;
        }
        return true;
    }
}
