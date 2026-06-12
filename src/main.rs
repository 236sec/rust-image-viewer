use std::env;
use eframe::egui;

mod images;
mod app;
use images::interface::ImageViewer;
use images::ppm::PPMImage;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <image_file>", args[0]);
        std::process::exit(1);
    }

    println!("Arguments: {:?}", args);

    let file_path = &args[1];
    match mapping_image_types(file_path) {
        Some(image_viewer) => {
            println!("Image dimensions: {:?}", image_viewer.get_dimensions());
            let (width, height) = image_viewer.get_dimensions();
            let options = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default().with_inner_size([width as f32, height as f32]),
                ..Default::default()
            };
            if let Err(e) = app::run_app(options, image_viewer) {
                eprintln!("Error running the app: {}", e);
                std::process::exit(1); 
            }
        }
        None => {
            eprintln!("Unsupported image type: {}", file_path);
            std::process::exit(1);
        }
    }
}

fn mapping_image_types(file_path: &str) -> Option<Box<dyn ImageViewer>> {
    if file_path.ends_with(".ppm") {
        let ppm_image = PPMImage::from_file(file_path).expect("Should be valid ppm file");
        Some(Box::new(ppm_image))
    } else {
        None
    }
}
