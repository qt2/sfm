use glam::Vec2;
use ndarray::Array2;

use crate::utils::rasterize::*;

/// 塗りつぶし形状トレイト
pub trait Shape {
    /// グリッドを指定した形状に従って塗りつぶす
    fn rasterize<T: Clone>(&self, array: &mut Array2<T>, value: T, grid_spacing: f32);
}

/// 線分
pub struct Line {
    pub a: Vec2,
    pub b: Vec2,
}

impl Line {
    /// 線分を作成
    pub fn new(a: Vec2, b: Vec2) -> Self {
        Line { a, b }
    }
}

impl Shape for Line {
    fn rasterize<T: Clone>(&self, array: &mut Array2<T>, value: T, grid_spacing: f32) {
        rasterize_line(array, self.a / grid_spacing, self.b / grid_spacing, value);
    }
}

/// 塗りつぶし矩形
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    /// 矩形を作成
    pub fn new(min: Vec2, max: Vec2) -> Self {
        Rect { min, max }
    }
}

impl Shape for Rect {
    fn rasterize<T: Clone>(&self, array: &mut Array2<T>, value: T, grid_spacing: f32) {
        rasterize_rect(
            array,
            self.min / grid_spacing,
            self.max / grid_spacing,
            value,
        );
    }
}

/// 塗りつぶし円
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}

impl Circle {
    /// 円を作成
    pub fn new(center: Vec2, radius: f32) -> Self {
        Circle { center, radius }
    }
}

impl Shape for Circle {
    fn rasterize<T: Clone>(&self, array: &mut Array2<T>, value: T, grid_spacing: f32) {
        rasterize_circle(
            array,
            self.center / grid_spacing,
            self.radius / grid_spacing,
            value,
        );
    }
}

/// 塗りつぶし多角形
pub struct Polygon {
    pub vertices: Vec<Vec2>,
}

impl Polygon {
    /// 多角形を作成
    pub fn new(vertices: Vec<Vec2>) -> Self {
        Polygon { vertices }
    }
}

impl Shape for Polygon {
    fn rasterize<T: Clone>(&self, array: &mut Array2<T>, value: T, grid_spacing: f32) {
        let scaled: Vec<Vec2> = self.vertices.iter().map(|v| *v / grid_spacing).collect();
        rasterize_polygon(array, scaled, value);
    }
}
