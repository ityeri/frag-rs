use sdl2::{
    pixels::{Color, PixelFormatEnum},
    render::Texture,
};

#[derive(Debug)]
pub enum CanvasError {
    OutOfCanvas,
}

pub struct RGB24PixelCanvas {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl RGB24PixelCanvas {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            data: vec![0u8; (width * height * 3) as usize],
        }
    }

    pub fn set_at(&mut self, x: u32, y: u32, color: Color) -> Result<(), CanvasError> {
        let offset = ((y * self.width + x) * 3) as usize;

        if let Some(buf) = self.data.get_mut(offset..offset + 3) {
            buf[0] = color.r;
            buf[1] = color.g;
            buf[2] = color.b;

            return Ok(());
        } else {
            return Err(CanvasError::OutOfCanvas);
        }
    }

    pub fn get_at(&mut self, x: u32, y: u32) -> Result<Color, CanvasError> {
        let offset = ((y * self.width + x) * 3) as usize;

        if let Some(_) = self.data.get_mut(offset) {
            return Ok(Color::RGB(
                self.data[offset],
                self.data[offset + 1],
                self.data[offset + 2],
            ));
        } else {
            return Err(CanvasError::OutOfCanvas);
        }
    }

    pub fn apply_to_texture(&mut self, texture: &mut Texture) -> Result<(), String> {
        let query = texture.query();
        let texture_width = query.width;
        let texture_height = query.height;

        if query.format != PixelFormatEnum::RGB24 {
            return Err("texture 의 포멧은 RGB24 여야만 합니다".to_string());
        } else if texture_width != self.width || texture_height != self.height {
            return Err("texture 의 크기와 캔버스의 크기가 일치해야 합니다".to_string());
        }

        texture.with_lock(None, |texture_buf, pitch| {
            let source_pitch = (self.width * 3) as usize;

            for y in 0..self.height {
                let mut source_slice = ((y * self.width * 3) as usize, 0usize);
                source_slice.1 = source_slice.0 + source_pitch;
                let source_buf = &self.data[source_slice.0..source_slice.1];

                let mut texture_slice = (y as usize * pitch, 0usize);
                texture_slice.1 = texture_slice.0 + source_pitch;
                let texture_buf = &mut texture_buf[texture_slice.0..texture_slice.1];

                texture_buf.copy_from_slice(source_buf);
            }
        })
    }
}
