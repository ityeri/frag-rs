use rayon::iter::IntoParallelIterator;
use rayon::prelude::*;

use crate::canvas::value_chunk::ValueChunk;

pub struct ValueCanvas<T: Send> {
    width: u32,
    height: u32,
    horizontal_chunks: u32,
    vertical_chunks: u32,
    chunks: Vec<ValueChunk<T>>,
}

impl<T: Send> ValueCanvas<T> {
    pub fn new<F>(
        width: u32,
        height: u32,
        horizontal_chunks: u32,
        vertical_chunks: u32,
        pixel_fn: F,
    ) -> Self
    where
        F: FnMut(u32, u32) -> T + Send + Sync + Copy,
    {
        let chunk_width = width as f64 / horizontal_chunks as f64;
        let chunk_height = height as f64 / vertical_chunks as f64;

        ValueCanvas {
            width,
            height,
            horizontal_chunks,
            vertical_chunks,
            chunks: (0..vertical_chunks)
                .flat_map(|chunk_y| (0..horizontal_chunks).map(move |chunk_x| (chunk_x, chunk_y)))
                .collect::<Vec<(u32, u32)>>()
                .into_par_iter()
                .map(|(chunk_x, chunk_y)| {
                    let min_x = (chunk_width * chunk_x as f64).ceil() as u32;
                    let min_y = (chunk_height * chunk_y as f64).ceil() as u32;

                    let max_x = (chunk_width * (chunk_x + 1u32) as f64).ceil() as u32;
                    let max_y = (chunk_height * (chunk_y + 2u32) as f64).ceil() as u32;

                    ValueChunk::new(
                        max_x - min_x,
                        max_y - min_y,
                        (min_y..max_y)
                            .flat_map(|y| (min_x..max_x).map(move |x| (x, y)))
                            .map(|(x, y)| pixel_fn.clone()(x, y))
                            .collect::<Vec<T>>(),
                    )
                })
                .collect::<Vec<ValueChunk<T>>>(),
        }
    }

    fn average_chunk_width(&self) -> f64 {
        self.width as f64 / self.horizontal_chunks as f64
    }
    fn average_chunk_height(&self) -> f64 {
        self.height as f64 / self.vertical_chunks as f64
    }

    fn get_chunk_at(&self, x: u32, y: u32) -> &ValueChunk<T> {
        &self.chunks[(self.horizontal_chunks * y + x) as usize]
    }

    pub fn get_at(&self, x: u32, y: u32) -> &T {
        let chunk_x = (x as f64 / self.average_chunk_width()) as u32;
        let chunk_y = (y as f64 / self.average_chunk_height()) as u32;

        let chunk_x_pixel = (self.average_chunk_width() * chunk_x as f64).ceil() as u32;
        let chunk_y_pixel = (self.average_chunk_height() * chunk_y as f64).ceil() as u32;

        let relative_x = x - chunk_x_pixel;
        let relative_y = y - chunk_y_pixel;

        return &self
            .get_chunk_at(chunk_x, chunk_y)
            .get_at(relative_x, relative_y);
    }
}
