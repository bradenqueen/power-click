package com.powertycoon.game;

import android.content.pm.ActivityInfo;
import android.os.Bundle;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    static {
        // Rust cdylib: crate `power_tycoon_mobile` -> libpower_tycoon_mobile.so
        System.loadLibrary("power_tycoon_mobile");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // There is no landscape phone layout yet: lock phones to portrait. Tablets
        // (smallest width >= 600dp) keep the manifest's fullUser orientation.
        // Safe before super.onCreate: it only asks the system for an orientation.
        if (getResources().getConfiguration().smallestScreenWidthDp < 600) {
            setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT);
        }
        super.onCreate(savedInstanceState);
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        // On Android 11 and older the default finishes the activity (and thus the game).
        // Keep the game alive in the background instead, like newer Android does.
        moveTaskToBack(true);
    }

    @Override
    protected void onDestroy() {
        // winit 0.30 ignores MainEvent::Destroy, so android_main never returns, and
        // GameActivity's native onDestroy (android_app_free) waits forever for it
        // (`while (!android_app->destroyed)`), hanging the main thread. winit also
        // cannot create a second EventLoop in the same process, so the process cannot
        // be reused anyway. The save was already written synchronously on suspend, so
        // kill the process before super.onDestroy() can block.
        android.os.Process.killProcess(android.os.Process.myPid());
        super.onDestroy();
    }
}
