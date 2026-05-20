use image::load_from_memory;
use minifb::{ Window, WindowOptions };

use std::{
    io::Read,
    net::TcpStream
};

const ADDR: &str = "127.0.0.1:7878";
fn main() -> std::io::Result<()> {
    let mut stream = TcpStream::connect(ADDR)?;

    let mut window = Window::new(
        "Screen share",
        1280,
        720,
        WindowOptions::default(),
    ).unwrap();

    while window.is_open() {
        let mut len_buf = [0u8; 4];

        stream.read_exact(&mut len_buf)?;
        let len = u32::from_be_bytes(len_buf) as usize;

        let mut jpeg_buf = vec![0u8; len];

        stream.read_exact(&mut jpeg_buf)?;

        let img = load_from_memory(&jpeg_buf).unwrap();
        let img = img.to_rgba8();

        let width = img.width() as usize;
        let height = img.height() as usize;

        let mut buffer = vec![0u32; width * height];

        for (i, pixel) in img.pixels().enumerate() {
            let r = pixel[0] as u32;
            let g = pixel[1] as u32;
            let b = pixel[2] as u32;

            buffer[i] = (r << 16) | (g << 8) | b;
        } 

        window.update_with_buffer(&buffer, width, height).unwrap();
    } 
    Ok(())
}
