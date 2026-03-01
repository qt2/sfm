use std::{fs::File, path::Path};

use image::{
    Delay, Frame, ImageResult, Rgb, RgbImage,
    codecs::gif::{GifEncoder, Repeat},
};
use imageproc::drawing::draw_filled_circle_mut;

use crate::{Field, PedestrianStatus, Simulator, simulator::TIME_STEP};

pub struct VisualizerConfig {
    pub scale_factor: f64,
    pub playback_speed: f64,
}

impl Default for VisualizerConfig {
    fn default() -> Self {
        VisualizerConfig {
            scale_factor: 4.0,
            playback_speed: 2.0,
        }
    }
}

pub struct Visualizer {
    config: VisualizerConfig,
    frames: Vec<RgbImage>,
    field_cache: Option<(u64, RgbImage)>,
}

impl Visualizer {
    pub fn new(config: VisualizerConfig) -> Self {
        Visualizer {
            frames: Vec::new(),
            field_cache: None,
            config,
        }
    }

    pub fn push_animation_frame(&mut self, simulator: &Simulator) {
        let field = &simulator.field;
        let scale = self.config.scale_factor;

        // フィールド画像をキャッシュから取得または生成 (1エントリのみ保持)
        if !matches!(&self.field_cache, Some((id, _)) if *id == field.unique_id) {
            self.field_cache = Some((field.unique_id, self.render_field(field)));
        }
        let mut img = self.field_cache.as_ref().unwrap().1.clone();

        // 歩行者を黒い円で描画 (半径 0.25m)
        let ped_radius = (0.25 / field.grid_spacing as f64 * scale).max(1.0) as i32;
        for ped in &simulator.pedestrians {
            if ped.status != PedestrianStatus::Active {
                continue;
            }

            let px = (ped.position.x as f64 / field.grid_spacing as f64 * scale) as i32;
            let py = (ped.position.y as f64 / field.grid_spacing as f64 * scale) as i32;
            let color = ped.color.unwrap_or(Rgb([0, 0, 0]));
            draw_filled_circle_mut(&mut img, (px, py), ped_radius, color);
        }

        self.frames.push(img);
    }

    pub fn save_animation(&self, path: impl AsRef<Path>) -> ImageResult<()> {
        let file = File::create(path)?;
        let mut encoder = GifEncoder::new(file);
        encoder.set_repeat(Repeat::Infinite)?;

        // GIFのディレイはセンチ秒(10ms)単位のため、0になると多くのビューアが100msとして扱う。
        // desired_delay_msが10ms未満の場合はフレームをスキップして速度を保つ。
        let desired_delay_ms = TIME_STEP as f64 / self.config.playback_speed * 1000.0;
        let frame_skip = (10.0 / desired_delay_ms).ceil().max(1.0) as usize;
        let delay_ms = (desired_delay_ms * frame_skip as f64).round().max(10.0) as u32;
        let delay = Delay::from_numer_denom_ms(delay_ms, 1);

        for img in self.frames.iter().step_by(frame_skip) {
            let rgba = image::DynamicImage::ImageRgb8(img.clone()).into_rgba8();
            let frame = Frame::from_parts(rgba, 0, 0, delay);
            encoder.encode_frame(frame)?;
        }

        Ok(())
    }

    fn render_field(&self, field: &Field) -> RgbImage {
        let (rows, cols) = field.dimension;
        let scale = self.config.scale_factor;
        let width = (cols as f64 * scale) as u32;
        let height = (rows as f64 * scale) as u32;

        // 白背景で初期化
        let mut img = RgbImage::from_pixel(width, height, Rgb([255u8, 255u8, 255u8]));

        // 目的地セル (distance == 0.0) を指定色で描画
        for (id, waypoint_map) in &field.waypoint_distance_maps {
            if let Some(Some(color)) = field.waypoint_colors.get(id) {
                for row in 0..rows {
                    for col in 0..cols {
                        if waypoint_map[(row, col)] == 0.0 {
                            let x0 = (col as f64 * scale) as u32;
                            let y0 = (row as f64 * scale) as u32;
                            let x1 = ((col + 1) as f64 * scale) as u32;
                            let y1 = ((row + 1) as f64 * scale) as u32;
                            for y in y0..y1.min(height) {
                                for x in x0..x1.min(width) {
                                    img.put_pixel(x, y, *color);
                                }
                            }
                        }
                    }
                }
            }
        }

        // 障害物セル (distance == 0.0) を灰色で描画
        for row in 0..rows {
            for col in 0..cols {
                if field.obstacle_distance_map[(row, col)] == 0.0 {
                    let x0 = (col as f64 * scale) as u32;
                    let y0 = (row as f64 * scale) as u32;
                    let x1 = ((col + 1) as f64 * scale) as u32;
                    let y1 = ((row + 1) as f64 * scale) as u32;
                    for y in y0..y1.min(height) {
                        for x in x0..x1.min(width) {
                            img.put_pixel(x, y, Rgb([128u8, 128u8, 128u8]));
                        }
                    }
                }
            }
        }

        img
    }
}
