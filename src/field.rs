use std::collections::BTreeMap;

use glam::{Vec2, Vec2Swizzles};
use image::Rgb;
use ndarray::Array2;

use crate::{
    shape::Shape,
    utils::{filters::sobel_filter, fmm, interpolate::bilinear_interpolate},
};

/// ディスタンスマップの初期値
pub const UNSET: f32 = 1e5;

/// フィールド作成用ビルダー
pub struct FieldBuilder {
    grid_spacing: f32,
    dimension: (usize, usize),
    obstacle_map: Array2<bool>,
    waypoint_maps: BTreeMap<u32, Array2<f32>>,
    waypoint_colors: BTreeMap<u32, Option<Rgb<u8>>>,
}

impl FieldBuilder {
    /// フィールドビルダーを作成
    ///
    /// `size` にはフィールドのサイズ (xy方向, 単位 m)、`grid_spacing` にはグリッドの格子間隔 (m) を指定します。
    pub fn new(size: Vec2, grid_spacing: f32) -> Self {
        let dimension = (size.yx() / grid_spacing).ceil().as_usizevec2().into();
        let obstacle_map = Array2::from_elem(dimension, false);

        FieldBuilder {
            grid_spacing,
            dimension,
            obstacle_map,
            waypoint_maps: BTreeMap::new(),
            waypoint_colors: BTreeMap::new(),
        }
    }

    /// 障害物を追加
    pub fn add_obstacle(&mut self, shape: impl Shape) {
        shape.rasterize(&mut self.obstacle_map, true, self.grid_spacing);
    }

    /// 目的地を追加
    ///
    /// `id` には各目的地ごとに固有のIDを設定します。`color` には可視化時の色を指定します。
    pub fn add_waypoint(&mut self, id: u32, shape: impl Shape, color: Option<Rgb<u8>>) {
        let mut map = Array2::from_elem(self.dimension, UNSET);
        shape.rasterize(&mut map, 0.0, self.grid_spacing);
        self.waypoint_maps.insert(id, map);
        self.waypoint_colors.insert(id, color);
    }

    /// フィールドをビルド
    ///
    /// フィールドの編集を終了し、障害物および目的地の距離計算を行います。
    pub fn build(self) -> Field {
        let mut obstacle_distance_map = self
            .obstacle_map
            .map(|&exist| if exist { 0.0 } else { UNSET });
        fmm::apply_fmm(
            &mut obstacle_distance_map,
            &Array2::from_elem(self.dimension, self.grid_spacing),
        );

        let fm2_margin = 1.0;
        let slowness_map = obstacle_distance_map.map(|&distance| {
            if distance <= 0.0 {
                f32::INFINITY
            } else if distance < fm2_margin {
                fm2_margin / distance * self.grid_spacing
            } else {
                self.grid_spacing
            }
        });

        let mut waypoint_distance_maps = self.waypoint_maps;
        for (&_waypoint_id, waypoint_distance_map) in waypoint_distance_maps.iter_mut() {
            fmm::apply_fmm(waypoint_distance_map, &slowness_map);
        }

        Field {
            grid_spacing: self.grid_spacing,
            dimension: self.dimension,
            obstacle_distance_map,
            waypoint_distance_maps,
            waypoint_colors: self.waypoint_colors,
            unique_id: rand::random(),
        }
    }
}

/// フィールド (マップ)
///
/// フィールドの作成には [`FieldBuilder`] を使用してください。
pub struct Field {
    pub grid_spacing: f32,
    pub dimension: (usize, usize),
    pub obstacle_distance_map: Array2<f32>,
    pub waypoint_distance_maps: BTreeMap<u32, Array2<f32>>,
    pub waypoint_colors: BTreeMap<u32, Option<Rgb<u8>>>,
    pub(crate) unique_id: u64,
}

impl Field {
    /// 最も近い障害物までの距離を取得
    pub fn distance_to_nearest_obstacle(&self, coord: Vec2) -> f32 {
        bilinear_interpolate(&self.obstacle_distance_map, coord / self.grid_spacing)
    }

    /// 指定した座標から目的地までの距離を取得
    pub fn distance_to_waypoint(&self, waypoint_id: u32, coord: Vec2) -> f32 {
        let map = &self.waypoint_distance_maps[&waypoint_id];
        bilinear_interpolate(&map, coord / self.grid_spacing)
    }

    /// 障害物からの距離の勾配を取得
    ///
    /// 勾配の近似計算にはSobelフィルタを使用する。
    pub fn gradient_to_obstacles(&self, coord: Vec2) -> Vec2 {
        let h = self.grid_spacing;
        sobel_filter(&self.obstacle_distance_map, coord / h, UNSET, h) / h
    }

    /// 指定した座標から目的地までの距離の勾配を取得
    ///
    /// 勾配の近似計算にはSobelフィルタを使用する。
    pub fn gradient_to_waypoint(&self, waypoint_id: u32, coord: Vec2) -> Vec2 {
        let h = self.grid_spacing;
        let map = &self.waypoint_distance_maps[&waypoint_id];
        sobel_filter(&map, coord / h, UNSET, h) / h
    }
}
