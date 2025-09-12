pub struct ValueChunk<T: Send> {
    pub width: u32,
    pub height: u32,
    data: Vec<T>,
}

impl<T: Send> ValueChunk<T> {
    pub fn new(width: u32, height: u32, data: Vec<T>) -> Self {
        ValueChunk {
            width,
            height,
            data,
        }
    }

    pub fn get_at(&self, x: u32, y: u32) -> &T {
        &self.data[(self.width * y + x) as usize]
    }
}
