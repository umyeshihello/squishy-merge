package com.christfans.squishymerge;

import android.content.Context;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.view.Display;
import android.view.Surface;
import android.view.WindowManager;

/** Measures how far the device leans to the left or right of the screen. */
final class LeanSensor implements SensorEventListener {
    interface Listener {
        /** Positive when the right edge of the screen is lower. */
        void onLean(float radians);
    }

    private final Listener listener;
    private final SensorManager sensors;
    private final Sensor sensor;
    private final Display display;

    @SuppressWarnings("deprecation")
    LeanSensor(Context context, Listener listener) {
        this.listener = listener;
        sensors = context.getSystemService(SensorManager.class);
        Sensor gravity = sensors.getDefaultSensor(Sensor.TYPE_GRAVITY);
        // Some phones have no separate gravity sensor. The accelerometer is only shakier.
        sensor = gravity != null ? gravity : sensors.getDefaultSensor(Sensor.TYPE_ACCELEROMETER);
        display = context.getSystemService(WindowManager.class).getDefaultDisplay();
    }

    void start() {
        if (sensor != null) {
            sensors.registerListener(this, sensor, SensorManager.SENSOR_DELAY_GAME);
        }
    }

    void stop() {
        sensors.unregisterListener(this);
    }

    @Override
    public void onSensorChanged(SensorEvent event) {
        float x = event.values[0];
        float y = event.values[1];
        float z = event.values[2];
        double total = Math.sqrt(x * x + y * y + z * z);
        if (total > 1) {
            // The sensor reports the push against gravity, which points up.
            listener.onLean((float) Math.asin(-screenX(x, y) / total));
        }
    }

    @Override
    public void onAccuracyChanged(Sensor sensor, int accuracy) {}

    /** Sensors measure along the natural sides of the device, which tablets hold sideways. */
    private float screenX(float x, float y) {
        switch (display.getRotation()) {
            case Surface.ROTATION_90:
                return -y;
            case Surface.ROTATION_180:
                return -x;
            case Surface.ROTATION_270:
                return y;
            default:
                return x;
        }
    }
}
