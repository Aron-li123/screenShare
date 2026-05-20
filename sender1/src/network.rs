use crossbeam_channel::Receiver;

use std::{
    io::Write,
    net::TcpListener,
    thread,
};

use crate::types::EncodedFrame;

pub fn start_network(rx: Receiver<EncodedFrame>) {

    thread::spawn(move || {
        let listener = TcpListener::bind("0.0.0.0:7878").unwrap();

        let (mut stream, _) = listener.accept().unwrap();


        loop {
            let frame = match rx.recv() {
                Ok(v) => v,
                Err(_) => break,
            };

            let len = frame.jpeg.len() as u32;

            if stream.write_all(&len.to_be_bytes()).is_err() {
                break;
            }

            if stream.write_all(&frame.jpeg).is_err() {
                break;
            }

        }
    });

}
