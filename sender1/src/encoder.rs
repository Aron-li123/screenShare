use crossbeam_channel::{ Sender, Receiver };
use image::{
    codecs::jpeg::JpegEncoder,
    ImageBuffer,
    Rgba,
};
use std::thread;

use crate::types::{
    RawFrame,
    EncodedFrame
};

pub fn start_encoder(workers: usize, rx: Receiver<RawFrame>, tx: Sender<EncodedFrame>) {

    for id in 0..workers {
        let tx = tx.clone();
        let rx = rx.clone();

        thread::spawn(move || {
            println!("encoder work {id} start");

            loop {
                let raw = match rx.recv(){
                    Ok(v)=>v,
                    Err(_) => break,
                };

                let img: ImageBuffer<Rgba<u8>,_> = ImageBuffer::from_raw(
                    raw.width as u32,
                    raw.height as u32,
                    raw.data,
                ).unwrap();

                let mut jpeg = vec![];

                let mut encoder = JpegEncoder::new_with_quality(&mut jpeg, 50);
                encoder.encode_image(&img).unwrap();

                let encoded = EncodedFrame{
                    jpeg,
                };

                let _ = tx.try_send(encoded);

            }
        });
    }

}


