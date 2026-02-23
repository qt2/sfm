use glam::Vec2;
use ndarray::ArrayRef2;

use super::interpolate::bilinear_interpolate;

/// 2次元グリッドにSobelフィルタを適用し、勾配ベクトルを返す
///
/// `coord` はグリッド座標 (world座標 / grid_spacing)。
/// `unset` はセンチネル値。該当セルは非UNSETの最大値 + `fill_increment` で置換する。
/// 戻り値の単位は (値の単位 / グリッド単位)。
pub fn sobel_filter(array: &ArrayRef2<f32>, coord: Vec2, unset: f32, fill_increment: f32) -> Vec2 {
    let s = |dx: f32, dy: f32| bilinear_interpolate(array, coord + Vec2::new(dx, dy));

    //   d{row}{col}: row/col が 0=+1, 1=0, 2=-1 グリッド方向
    let d00 = s(-1.0, 1.0);
    let d01 = s(0.0, 1.0);
    let d02 = s(1.0, 1.0);
    let d10 = s(-1.0, 0.0);
    let d12 = s(1.0, 0.0);
    let d20 = s(-1.0, -1.0);
    let d21 = s(0.0, -1.0);
    let d22 = s(1.0, -1.0);

    // UNSET値を「非UNSETの最大値 + fill_increment」で置換 (全てUNSETなら最大値を0とする)
    let fill = [d00, d01, d02, d10, d12, d20, d21, d22]
        .iter()
        .copied()
        .filter(|&v| v < unset)
        .fold(0.0_f32, f32::max)
        + fill_increment;
    let (d00, d01, d02, d10, d12, d20, d21, d22) = (
        d00.min(fill),
        d01.min(fill),
        d02.min(fill),
        d10.min(fill),
        d12.min(fill),
        d20.min(fill),
        d21.min(fill),
        d22.min(fill),
    );

    // Sobelフィルタ (ステップ幅 1 グリッド単位)
    //   Gx: [[-1, 0, +1], [-2, 0, +2], [-1, 0, +1]] / 8
    //   Gy: [[+1,+2, +1], [ 0, 0,  0], [-1,-2, -1]] / 8
    let gx = (-d00 + d02 - 2.0 * d10 + 2.0 * d12 - d20 + d22) / 8.0;
    let gy = (d00 + 2.0 * d01 + d02 - d20 - 2.0 * d21 - d22) / 8.0;

    Vec2::new(gx, gy)
}
