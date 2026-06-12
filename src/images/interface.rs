use eframe::egui;

pub trait PixelDisplay {
    fn render_pixel(&self, location: (u32, u32), color: egui::Color32);
}

pub trait ImageViewer {
    fn from_file(file_path: &str) -> Option<Self>
    where
        Self: Sized;
    fn display(&self, display: &dyn PixelDisplay);
    fn get_dimensions(&self) -> (u32, u32);
}
