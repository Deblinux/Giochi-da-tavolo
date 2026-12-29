use crate::i18n::Key;
use eframe::egui::Color32;

pub struct Theme {
    pub name: Key,
    pub light: Color32,
    pub dark: Color32,
    pub white: (Color32, Color32),
    pub black: (Color32, Color32),
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 { Color32::from_rgb(r, g, b) }

pub const THEMES: [Theme; 3] = [
    Theme { name: Key::ThemeClassic, light: rgb(238, 238, 210), dark: rgb(118, 150, 86),
        white: (rgb(255, 255, 255), rgb(30, 30, 30)), black: (rgb(64, 62, 60), rgb(10, 10, 10)) },
    Theme { name: Key::ThemeWood, light: rgb(232, 200, 150), dark: rgb(150, 96, 54),
        white: (rgb(255, 242, 214), rgb(80, 45, 20)), black: (rgb(74, 40, 22), rgb(25, 12, 5)) },
    Theme { name: Key::ThemeContrast, light: rgb(255, 255, 255), dark: rgb(90, 130, 200),
        white: (rgb(255, 225, 0), rgb(0, 0, 0)), black: (rgb(0, 0, 0), rgb(255, 255, 255)) },
];
