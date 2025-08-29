use crate::scroll::camera::Camera;
use glam::IVec2;
use glam::Vec2;
use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::event::WindowEvent;

pub struct ScrollApplicationAdaptor {
    camera: Camera,
    goal_zoom: f32,
    zoom_softness: f32,
    wheel_sensitivity: f32,
    mouse_rel: IVec2,
}

impl ScrollApplicationAdaptor {
    pub fn new(initial_screen_size: (u32, u32)) -> Self {
        Self {
            camera: Camera::new(
                Vec2::new(0.0, 0.0),
                1.0,
                Vec2::new(
                    initial_screen_size.0 as f32 / 2.0,
                    initial_screen_size.1 as f32 / 2.0,
                ),
                if initial_screen_size.0 < initial_screen_size.1 {
                    initial_screen_size.0 as f32 / 2.0
                } else {
                    initial_screen_size.1 as f32 / 2.0
                },
            ),
            goal_zoom: 1.0,
            zoom_softness: 0.06,
            wheel_sensitivity: 0.05_f32,
            mouse_rel: IVec2::new(0, 0),
        }
    }

    pub fn get_camera(&self) -> &Camera {
        &self.camera
    }

    pub fn update(&mut self, dt: f32, event_pump: &EventPump) {
        let mut zoom_delta = (self.goal_zoom - self.camera.zoom) / self.zoom_softness * dt;
        if self.goal_zoom - self.camera.zoom < zoom_delta {
            zoom_delta = self.goal_zoom - self.camera.zoom;
        }
        self.camera.zoom += zoom_delta;

        let mouse_state = event_pump.mouse_state();
        if mouse_state.is_mouse_button_pressed(sdl2::mouse::MouseButton::Left) {
            let world_rel = self
                .camera
                .unproject_scalev(Vec2::new(self.mouse_rel.x as f32, self.mouse_rel.y as f32));
            self.camera.position -= world_rel;
        }
        self.mouse_rel = IVec2::new(0, 0);
    }
    pub fn event(&mut self, event: &Event) {
        match event {
            Event::MouseMotion { xrel, yrel, .. } => {
                self.mouse_rel = IVec2::new(*xrel, *yrel);
            }
            Event::MouseWheel {
                x, y, direction, ..
            } => {
                self.goal_zoom *= 1f32 + (*y as f32) * self.wheel_sensitivity;
            }
            Event::Window { win_event, .. } => match win_event {
                WindowEvent::Resized(width, height) => {
                    self.camera.screen_center =
                        Vec2::new(*width as f32 / 2.0, *height as f32 / 2.0);

                    self.camera.screen_radius = if *width < *height {
                        *width as f32 / 2.0
                    } else {
                        *height as f32 / 2.0
                    }
                }

                _ => {}
            },

            _ => {}
        }
    }
}
