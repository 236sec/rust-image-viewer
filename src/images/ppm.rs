use crate::images::interface::ImageViewer;
use crate::images::interface::PixelDisplay;
use std::fs::File;
use std::io::{self, BufReader, ErrorKind, Read};
use eframe::egui;

#[derive(Debug)]
pub struct PPMImageHeader {
    magic_number: String,
    width: u32,
    height: u32,
    max_color_value: u32,
}

#[derive(Debug)]
pub struct PPMImage {
    header: PPMImageHeader,
    pixels: Vec<egui::Color32>,
}

impl ImageViewer for PPMImage {
    fn from_file(file_path: &str) -> Option<Self> {
        let (header, mut reader) = parse_ppm_header(file_path).ok()?;
        let pixels = parse_ppm_pixels(&header, &mut reader).ok()?;
        Some(PPMImage {
            header,
            pixels,
        })
    }

    fn display(&self, display: &dyn PixelDisplay) {
        for (index, color) in self.pixels.iter().enumerate() {
            let x = (index as u32) % self.header.width;
            let y = (index as u32) / self.header.width;
            display.render_pixel((x, y), *color);
        }
    }

    fn get_dimensions(&self) -> (u32, u32) {
        (self.header.width, self.header.height)
    }
}

fn next_token<R: Read>(reader: &mut BufReader<R>) -> io::Result<String> {
    let mut token = Vec::new();
    let mut in_comment = false;

    loop {
        let mut byte = [0u8; 1];
        // Read byte by byte
        if reader.read(&mut byte)? == 0 {
            if token.is_empty() {
                return Err(io::Error::new(ErrorKind::UnexpectedEof, "EOF reached"));
            }
            break;
        }

        let ch = byte[0] as char;

        if in_comment {
            if ch == '\n' || ch == '\r' {
                in_comment = false;
            }
            continue;
        }

        if ch == '#' {
            in_comment = true;
            continue;
        }

        if ch.is_whitespace() {
            if !token.is_empty() {
                break; // End of current token
            }
            continue; // Skip leading whitespace
        }

        token.push(byte[0]);
    }

    String::from_utf8(token)
        .map_err(|e| io::Error::new(ErrorKind::InvalidData, e))
}

fn parse_ppm_header(path: &str) -> io::Result<(PPMImageHeader, BufReader<File>)> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);

    // 1. Magic Number (P3 or P6)
    let magic_number = next_token(&mut reader)?;
    if magic_number != "P3" && magic_number != "P6" {
        return Err(io::Error::new(ErrorKind::InvalidData, "Not a valid PPM file"));
    }

    let width_str = next_token(&mut reader)?;
    let width = width_str.parse::<u32>().map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;

    let height_str = next_token(&mut reader)?;
    let height = height_str.parse::<u32>().map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;

    let max_color_value_str = next_token(&mut reader)?;
    let max_color_value = max_color_value_str.parse::<u32>().map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;

    Ok((
        PPMImageHeader {
            magic_number,
            width,
            height,
            max_color_value,
        },
        reader
    ))
}

fn parse_ppm_pixels(header: &PPMImageHeader, reader: &mut BufReader<File>) -> io::Result<Vec<egui::Color32>> {
    if header.max_color_value == 0 {
        return Err(io::Error::new(ErrorKind::InvalidData, "PPM max color value cannot be 0"));
    }

    let pixel_count = (header.width as usize)
        .checked_mul(header.height as usize)
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "PPM dimensions are too large"))?;

    match header.magic_number.as_str() {
        "P3" => {
            let mut pixels = Vec::with_capacity(pixel_count);
            for _ in 0..pixel_count {
                let red = next_token(reader)?.parse::<u32>().map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;
                let green = next_token(reader)?.parse::<u32>().map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;
                let blue = next_token(reader)?.parse::<u32>().map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;
                pixels.push(color_from_ppm(red, green, blue, header.max_color_value));
            }
            Ok(pixels)
        }
        "P6" => {
            let mut raw_bytes = Vec::new();
            reader.read_to_end(&mut raw_bytes)?;

            let expected_bytes = pixel_count
                .checked_mul(3)
                .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "PPM image is too large"))?;

            if raw_bytes.len() < expected_bytes {
                return Err(io::Error::new(ErrorKind::UnexpectedEof, "PPM pixel data is truncated"));
            }

            let mut pixels = Vec::with_capacity(pixel_count);
            for chunk in raw_bytes[..expected_bytes].chunks_exact(3) {
                pixels.push(color_from_ppm(chunk[0] as u32, chunk[1] as u32, chunk[2] as u32, header.max_color_value));
            }
            Ok(pixels)
        }
        _ => Err(io::Error::new(ErrorKind::InvalidData, "Unsupported PPM format")),
    }
}

fn color_from_ppm(red: u32, green: u32, blue: u32, max_color_value: u32) -> egui::Color32 {
    let red = scale_color(red, max_color_value);
    let green = scale_color(green, max_color_value);
    let blue = scale_color(blue, max_color_value);

    egui::Color32::from_rgb(red, green, blue)
}

fn scale_color(component: u32, max_color_value: u32) -> u8 {
    let scaled = ((component as u64 * 255) + (max_color_value as u64 / 2)) / max_color_value as u64;
    scaled.min(255) as u8
}