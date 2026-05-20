pub struct RawFrame {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

pub struct EncodedFrame {
    pub jpeg: Vec<u8>,
}


