mod chess;
mod connect4;
mod dots;
mod draughts;
mod game;
mod gomoku;
mod quarto;
mod tablut;
mod morris;
mod pieces;
mod reversi;
mod shell;
mod style;
mod theme;
mod halma;
mod pentago;
mod mancala;
mod backgammon;
mod oware;
mod pente;
mod abalone;
mod blokus_duo;
mod go;
mod stratego;
mod hex;
mod home_about;
mod i18n;
mod i18n_games;
mod prefs;

use eframe::egui;

fn main() -> eframe::Result {
    let old_pc = std::env::args().any(|a| a == "--pc-datato");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 680.0])
            .with_min_inner_size([780.0, 540.0]),
        // niente buffer che un programma 2D non usa
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        ..Default::default()
    };
    let mut shell = shell::Shell::new(old_pc);
    shell.load_prefs(prefs::config_path(), i18n::Lang::from_env());
    eframe::run_native(i18n::t(shell.lang, i18n::Key::AppTitle), options, Box::new(move |cc| {
        style::apply(&cc.egui_ctx, shell.dark());
        Ok(Box::new(shell))
    }))
}
