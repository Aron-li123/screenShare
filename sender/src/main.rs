use image::{ codecs::jpeg::JpegEncoder, ImageBuffer, Rgba };
use scrap::{ Capturer,Display };
use std::{
    io::{ ErrorKind::WouldBlock,Write },
    net::TcpListener,
    thread,
    time::Duration,
}; 
const ADDR: &str = "127.0.0.1:7878";
fn main() -> std::io::Result<()> {
    println!("等待客户端连接进来...");
    let listener = TcpListener::bind(ADDR)?;
    let (mut stream, _) = listener.accept()?;

    let display = Display::primary()?;
    let mut capturer = Capturer::new(display)?;

    let width = capturer.width();
    let height = capturer.height();

    loop {
        let frame = match capturer.frame() {
            Ok(frame) => frame,
            Err(error) if error.kind() == WouldBlock => {
                thread::sleep(Duration::from_millis(10));
                continue;
            } 
            Err(error) => panic!("捕获失败：{} ", error),
        }; 
        let mut rgba = Vec::with_capacity(width * height * 4);
        for chunk in frame.chunks(4) {
            rgba.push(chunk[2]);
            rgba.push(chunk[1]);
            rgba.push(chunk[0]);
            rgba.push(255);
        } 

        let img: ImageBuffer<Rgba<u8>, _> = ImageBuffer::from_raw(width as u32, height as u32, rgba).unwrap();

        let mut jpeg_data = vec![];
        let mut encoder = JpegEncoder::new_with_quality(&mut jpeg_data, 60);
        encoder.encode_image(&img).unwrap();
        let len = jpeg_data.len() as u32;
        stream.write_all(&len.to_be_bytes())?;
        stream.write_all(&jpeg_data)?;

        thread::sleep(Duration::from_millis(16));
    } 

    Ok(())
} 
