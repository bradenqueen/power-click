package com.powertycoon.game;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    static {
        // Rust cdylib: crate `power_tycoon_mobile` -> libpower_tycoon_mobile.so
        System.loadLibrary("power_tycoon_mobile");
    }
}
