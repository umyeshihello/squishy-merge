package com.christfans.squishymerge;

import android.annotation.SuppressLint;
import android.content.Context;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import quad_native.QuadNative;

/** The surface the game renders to. Forwards touches to the native side. */
final class GameView extends SurfaceView implements SurfaceHolder.Callback {
    private static final int PHASE_MOVED = 0;
    private static final int PHASE_ENDED = 1;
    private static final int PHASE_STARTED = 2;
    private static final int PHASE_CANCELLED = 3;

    GameView(Context context) {
        super(context);
        getHolder().addCallback(this);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        QuadNative.surfaceOnSurfaceCreated(holder.getSurface());
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        QuadNative.surfaceOnSurfaceChanged(holder.getSurface(), width, height);
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        QuadNative.surfaceOnSurfaceDestroyed(holder.getSurface());
    }

    // There is nothing to click for accessibility services: the game is one canvas.
    @SuppressLint("ClickableViewAccessibility")
    @Override
    public boolean onTouchEvent(MotionEvent event) {
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                send(event, event.getActionIndex(), PHASE_STARTED);
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP:
                send(event, event.getActionIndex(), PHASE_ENDED);
                break;
            case MotionEvent.ACTION_MOVE:
                sendAll(event, PHASE_MOVED);
                break;
            case MotionEvent.ACTION_CANCEL:
                sendAll(event, PHASE_CANCELLED);
                break;
            default:
                break;
        }
        return true;
    }

    private static void sendAll(MotionEvent event, int phase) {
        for (int index = 0; index < event.getPointerCount(); index++) {
            send(event, index, phase);
        }
    }

    private static void send(MotionEvent event, int index, int phase) {
        QuadNative.surfaceOnTouch(
                event.getPointerId(index), phase, event.getX(index), event.getY(index));
    }
}
