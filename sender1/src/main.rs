
mod capture;
mod encoder;
mod network;
mod types;

use crossbeam_channel::bounded;

fn main() {
    let (raw_tx, raw_rx) = bounded(3);

    let (enc_tx, enc_rx) = bounded(3);

    capture::start_capture(raw_tx);
    encoder::start_encoder(
        num_cpus::get(),
        raw_rx,
        enc_tx
    );

    network::start_network(enc_rx);

    loop {
        std::thread::park();
    }


}
