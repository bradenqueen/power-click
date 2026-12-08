// Release builds on Windows: no console window behind the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    power_tycoon::run();
}
