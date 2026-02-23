use glam::Vec2;
use ndarray::ArrayRef2;

/// 2次元グリッドをバイリニア補完
pub fn bilinear_interpolate(array: &ArrayRef2<f32>, coord: Vec2) -> f32 {
    let (rows, cols) = array.dim();

    let col_f = coord.x.clamp(0.0, (cols - 1) as f32);
    let row_f = coord.y.clamp(0.0, (rows - 1) as f32);

    let col0 = col_f.floor() as usize;
    let row0 = row_f.floor() as usize;
    let tx = col_f - col0 as f32;
    let ty = row_f - row0 as f32;

    let col1 = (col0 + 1).min(cols - 1);
    let row1 = (row0 + 1).min(rows - 1);

    let v00 = array[[row0, col0]];
    let v10 = array[[row0, col1]];
    let v01 = array[[row1, col0]];
    let v11 = array[[row1, col1]];

    let v_top = v00 * (1.0 - tx) + v10 * tx;
    let v_bot = v01 * (1.0 - tx) + v11 * tx;

    v_top * (1.0 - ty) + v_bot * ty
}
