use glam::Vec2;

pub struct Camera {
    pub position: Vec2,
    pub zoom: f32,
    pub screen_center: Vec2,
    pub screen_radius: f32,
}

impl Camera {
    pub fn new(position: Vec2, zoom: f32, screen_center: Vec2, screen_radius: f32) -> Self {
        Self {
            position,
            zoom,
            screen_center,
            screen_radius,
        }
    }

    pub fn project(&self, v: Vec2) -> Vec2 {
        let relative_pos = v - self.position;
        let mut screen_sized_pos = relative_pos * self.zoom * self.screen_radius;
        screen_sized_pos.y = -screen_sized_pos.y;

        screen_sized_pos + self.screen_center
    }

    pub fn project_scalev(&self, mut v: Vec2) -> Vec2 {
        v.y = -v.y;
        v * self.zoom * self.screen_radius
    }
    pub fn project_scalef32(&self, n: f32) -> f32 {
        n * self.zoom * self.screen_radius
    }

    pub fn unproject(&self, v: Vec2) -> Vec2 {
        let mut center_adjusted_pos = (v - self.screen_center);
        center_adjusted_pos.y *= -1.0;

        center_adjusted_pos / self.screen_radius / self.zoom + self.position
    }

    pub fn unproject_scalev(&self, mut v: Vec2) -> Vec2 {
        v.y = -v.y;
        v / self.screen_radius / self.zoom
    }
    pub fn unproject_scalef32(&self, n: f32) -> f32 {
        n / self.screen_radius / self.zoom
    }
}
