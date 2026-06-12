#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![expect(rustdoc::missing_crate_level_docs)] // it's an example

use crate::images::interface::{ImageViewer, PixelDisplay};
use eframe::egui;

pub fn run_app(options: eframe::NativeOptions, image: Box<dyn ImageViewer>) -> eframe::Result {
    eframe::run_native(
        "Image Viewer",
        options,
        Box::new(move |_cc| Ok(Box::new(MyApp { image }))),
    )
}

struct MyApp {
    image: Box<dyn ImageViewer>,
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let (width, height) = self.image.get_dimensions();
        let (_, painter) = ui.allocate_painter(egui::vec2(width as f32, height as f32), egui::Sense::hover());
        self.image.display(&painter);
    }
}

impl PixelDisplay for egui::Painter {
    fn render_pixel(&self, location: (u32, u32), color: egui::Color32) {
        let top_left = egui::pos2(location.0 as f32, location.1 as f32);
        let rect = egui::Rect::from_min_size(top_left, egui::vec2(1.0, 1.0));
        self.rect_filled(rect, 0.0, color);
    }
}