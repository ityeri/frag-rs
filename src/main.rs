mod canvas;
mod chunk;
mod clock;
mod pixel_canvas;
mod scroll;
use crate::canvas::ValueCanvas;
use crate::clock::Clock;
use crate::clock::current_time_seconds;
use crate::pixel_canvas::RGB24PixelCanvas;
use crate::scroll::ScrollApplicationAdaptor;
use glam::Vec2;
use num_complex::Complex;
use sdl2::event::{Event, WindowEvent};
use sdl2::pixels::Color;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;

// 픽셀 찍어주는거 만들기
fn main() {
    let mut screen_width: u32 = 500;
    let mut screen_height: u32 = 500;

    let mut rendering_width = screen_width;
    let mut rendering_height = screen_height;

    let fps = 60 as f32;
    let mut clock = Clock::new(1.0 / fps);
    let mut adaptor = ScrollApplicationAdaptor::new((screen_width, screen_height));

    let sdl = sdl2::init().unwrap();
    // 비디오 서브 시스템 뭐시기 하는데 걍 비디오 시스템 접근용 계?층 암튼 그거 핸들러ㅓ
    let video = sdl.video().unwrap();
    let window = video
        // 윈도우 빌드 해주는 칭구 만들기 (아까 그 핸들러 뭐시기로다가ㅓㅓ)
        .window("와ㅈ샍으", screen_width, screen_height)
        // 윈도우 위치를 디스플레이 가ㄴ운대로 ㅓㅅ설정ㅣljj.
        .position_centered()
        .resizable()
        .build() // 걍 빌더로 빌더 돌리는
        .unwrap();
    let mut canvas = window.into_canvas().build().unwrap();
    let mut event_pump = sdl.event_pump().unwrap();

    let texture_creator = canvas.texture_creator();
    let mut render_texture = texture_creator
        .create_texture_streaming(PixelFormatEnum::RGB24, screen_width, screen_height)
        .map_err(|e| e.to_string())
        .unwrap();
    let mut render_canvas = RGB24PixelCanvas::new(screen_width, screen_height);

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::Window { win_event, .. } => match win_event {
                    WindowEvent::Resized(width, height) => {
                        screen_width = width as u32;
                        screen_height = height as u32;

                        rendering_width = screen_width;
                        rendering_height = screen_height;

                        render_texture = texture_creator
                            .create_texture_streaming(
                                PixelFormatEnum::RGB24,
                                rendering_width,
                                rendering_height,
                            )
                            .map_err(|e| e.to_string())
                            .unwrap();
                        render_canvas = RGB24PixelCanvas::new(rendering_width, rendering_height);
                    }
                    _ => {}
                },
                _ => {}
            }

            adaptor.event(&event);
        }

        adaptor.update(clock.last_dt, &event_pump);

        let start_time = current_time_seconds();

        let render_data_array =
            ValueCanvas::new(rendering_width, rendering_height, 8, 1, |(x, y)| {
                let world_pos = adaptor.get_camera().project(Vec2::new(x as f32, y as f32));
                return Color::BLACK;

                /*
                if world_pos.length() < 2.0 {
                    return Color::BLACK;
                } else {
                    return Color::WHITE;
                }
                */
            });

        let end_time = current_time_seconds();
        let elapsed_time = end_time - start_time;

        println!("{}", elapsed_time);

        for y in 0..rendering_height {
            for x in 0..rendering_width {
                let color = render_data_array.get_at(x, y);
                render_canvas
                    .set_at(x, y, Color::RGB(color.r, color.g, color.b))
                    .unwrap();
            }
        }

        render_canvas.apply_to_texture(&mut render_texture).unwrap();

        canvas
            .copy(
                &render_texture,
                None,
                Rect::new(0, 0, screen_width, screen_height),
            )
            .unwrap();

        canvas.present();
        clock.tick(fps);
    }
}

/*
    {
        let camera = adaptor.get_camera();

        for y in 0..screen_height {
            for x in 0..screen_width {
                let world_pos = camera.unproject(Vec2::new(x as f32, y as f32));

                /*
                if world_pos.length() < 1.0 {
                    render_canvas.set_at(x, y, Color::WHITE);
                } else {
                    render_canvas.set_at(x, y, Color::BLACK);
                }
                */

                let c = Complex::new(world_pos.x, world_pos.y);
                let mut z = Complex::new(0f32, 0f32);
                let mut loops = 0;
                let mut is_diverge = false;

                loop {
                    z = z * z + c;
                    loops += 1;

                    if 100 <= loops {
                        break;
                    }
                    if 2.0 < z.norm() {
                        is_diverge = true;
                        break;
                    }
                }

                if is_diverge {
                } else {
                    render_canvas.set_at(x, y, Color::BLACK);
                }
            }
        }
    }
*/
