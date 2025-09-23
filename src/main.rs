mod canvas;
mod chunk;
mod color;
mod pixel_canvas;
use crate::canvas::ValueCanvas;
use crate::color::feather;
use crate::pixel_canvas::RGB24PixelCanvas;
use clock::Clock;
use glam::{DVec2, Vec2};
use num_complex::Complex;
use scrollrs::{Projector, ScrollAdaptor};
use sdl2::event::{Event, WindowEvent};
use sdl2::mouse::MouseWheelDirection;
use sdl2::pixels::Color;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;

fn main() {
    let mut screen_width: u32 = 500;
    let mut screen_height: u32 = 500;

    let rendering_resolution_ratio = 1.0;
    let mut rendering_width = (screen_width as f64 * rendering_resolution_ratio) as u32;
    let mut rendering_height = (screen_height as f64 * rendering_resolution_ratio) as u32;

    let fps: f64 = 120.0;
    let mut clock = Clock::new(1.0 / fps);

    let mut adaptor = ScrollAdaptor::new(
        rendering_width as f64,
        rendering_height as f64,
        None,
        None,
        None,
    );
    let wheel_sensitivity = 0.02;
    let sdl = sdl2::init().unwrap();

    let video = sdl.video().unwrap();
    let window = video
        .window("와ㅈ샍으", screen_width, screen_height)
        .position_centered()
        .resizable()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();
    let texture_creator = canvas.texture_creator();

    let mut event_pump = sdl.event_pump().unwrap();

    'running: loop {
        let dt = clock.last_dt;

        let mouse_state = event_pump.mouse_state();

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::Window { win_event, .. } => {
                    if let WindowEvent::Resized(width, height) = win_event {
                        screen_width = width as u32;
                        screen_height = height as u32;

                        rendering_width = (screen_width as f64 * rendering_resolution_ratio) as u32;
                        rendering_height =
                            (screen_height as f64 * rendering_resolution_ratio) as u32;

                        adaptor = adaptor.resized(
                            rendering_width as f64,
                            rendering_height as f64,
                            None,
                            None,
                        );
                    }
                }
                Event::MouseMotion {
                    x, y, xrel, yrel, ..
                } => {
                    if mouse_state.left() {
                        let camera_delta = adaptor.unproject_scalev(DVec2::new(
                            xrel as f64 * rendering_resolution_ratio,
                            yrel as f64 * rendering_resolution_ratio,
                        ));
                        adaptor = adaptor.moved(-camera_delta);
                    }
                }
                Event::MouseWheel {
                    x, y, direction, ..
                } => {
                    let amount = match direction {
                        MouseWheelDirection::Normal => y,
                        MouseWheelDirection::Flipped => -y,
                        _ => 0,
                    };
                    adaptor = adaptor.zoom(amount as f64 * wheel_sensitivity);
                }

                _ => {}
            }
        }

        let render_data_array =
            ValueCanvas::new(rendering_width, rendering_height, 16, 16, |x, y| {
                let world_pos = adaptor.unproject(DVec2::new(x as f64, y as f64));

                let c = Complex::new(world_pos.x, world_pos.y);
                let mut z = Complex::new(0f64, 0f64);
                let mut loops = 0;
                let mut is_diverge = false;

                loop {
                    z = z * z + c;
                    loops += 1;

                    if 500 <= loops {
                        break;
                    }
                    if 2.0 < z.norm() {
                        is_diverge = true;
                        break;
                    }
                }

                if is_diverge {
                    feather(loops as f64)
                } else {
                    Color::BLACK
                }
            });

        let mut render_texture = texture_creator
            .create_texture_streaming(PixelFormatEnum::RGB24, rendering_width, rendering_height)
            .map_err(|e| e.to_string())
            .unwrap();

        let mut render_canvas = RGB24PixelCanvas::new(rendering_width, rendering_height);

        for y in 0..rendering_height {
            for x in 0..rendering_width {
                let color = render_data_array.get_at(x, y);
                render_canvas
                    .set_at(x, y, Color::RGB(color.r, color.g, color.b))
                    .unwrap();
            }
        }

        render_canvas.apply_to_texture(&mut render_texture).unwrap();

        adaptor = adaptor.updated(clock.last_dt);
        canvas
            .copy(
                &render_texture,
                None,
                Rect::new(0, 0, screen_width, screen_height),
            )
            .unwrap();

        canvas.present();
        clock = clock.tick(fps);
    }
}
