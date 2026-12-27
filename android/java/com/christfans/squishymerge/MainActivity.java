package com.christfans.squishymerge;

import android.app.Activity;
import android.os.Build;
import android.os.Bundle;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.KeyEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import quad_native.QuadNative;

/** Hosts the native game in full screen. */
public final class MainActivity extends Activity {
    static {
        System.loadLibrary("squishy_merge");
    }

    /** Starting a vibration can block, so it must not happen on the game thread. */
    private final ExecutorService vibrations = Executors.newSingleThreadExecutor();
    private Vibrator vibrator;
    private LeanSensor leanSensor;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        vibrator = getSystemService(Vibrator.class);
        leanSensor = new LeanSensor(this, MainActivity::onLean);
        // Creates the private directory that the native side saves to.
        getFilesDir();
        setContentView(new GameView(this));
        QuadNative.activityOnCreate(this);
    }

    @Override
    protected void onResume() {
        super.onResume();
        QuadNative.activityOnResume();
        leanSensor.start();
    }

    @Override
    protected void onPause() {
        super.onPause();
        leanSensor.stop();
        QuadNative.activityOnPause();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        QuadNative.activityOnDestroy();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    /** The game decides what "back" means and treats it like the escape key. */
    @SuppressWarnings("deprecation")
    @Override
    public void onBackPressed() {
        QuadNative.surfaceOnKeyDown(KeyEvent.KEYCODE_ESCAPE);
        QuadNative.surfaceOnKeyUp(KeyEvent.KEYCODE_ESCAPE);
    }

    /** Implemented in platform.rs. */
    private static native void onLean(float radians);

    /** Called from native code. */
    @SuppressWarnings("unused")
    public void vibrate(int milliseconds) {
        if (vibrator != null && vibrator.hasVibrator()) {
            VibrationEffect effect =
                    VibrationEffect.createOneShot(milliseconds, VibrationEffect.DEFAULT_AMPLITUDE);
            vibrations.execute(() -> vibrator.vibrate(effect));
        }
    }

    /** Called from native code. */
    @SuppressWarnings("unused")
    public void moveToBackground() {
        runOnUiThread(() -> moveTaskToBack(true));
    }

    @SuppressWarnings("deprecation")
    private void hideSystemBars() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController controller = getWindow().getInsetsController();
            controller.hide(WindowInsets.Type.systemBars());
            controller.setSystemBarsBehavior(
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
    }
}
