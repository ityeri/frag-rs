use sdl2::pixels::Color;

pub fn feather(n: f64) -> Color {
    let r = ((n * 0.1).sin() * 256.0) as u8;
    let g = ((n * 0.1).cos() * 256.0) as u8;

    Color::RGB(r, g, 255)
}
