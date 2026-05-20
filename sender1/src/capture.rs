use scrap::{
    Capturer,
    Display
};
use std::{
    io::ErrorKind::WouldBlock,
    thread,
    time::Duration,
};
use crossbeam_channel::Sender;

use crate::types::RawFrame;

pub fn start_capture(tx: Sender<RawFrame>) {
    thread::spawn(move || {
        let display = Display::primary().unwrap();
        let mut capture = Capturer::new(display).unwrap();

        let width = capture.width();
        let height = capture.height();

        loop {
            match capture.frame() {
                Ok(frame) => {
                    let mut rgba = Vec::with_capacity(width * height * 4);
                    for chunk in frame.chunks(4) {
                        rgba.push(chunk[2]);
                        rgba.push(chunk[1]);
                        rgba.push(chunk[0]);
                        rgba.push(255);
                    }

                    let raw = RawFrame{

                        width,
                        height,
                        data: rgba,
                    };

                    let _ = tx.try_send(raw);

                }
                Err(error) if error.kind() == WouldBlock => {
                    thread::sleep(Duration::from_millis(3));
                }
                Err(e) => {
                    println!("capture error {}", e);
                }
            }
        }
    });
}
