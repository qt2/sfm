use std::collections::BinaryHeap;

use ndarray::{Array2, ArrayRef2};

use crate::simulator::field::UNSET;

struct Cell {
    u: f32,
    index: (usize, usize),
}

impl Cell {
    fn new(u: f32, index: (usize, usize)) -> Self {
        Cell { u, index }
    }
}

impl PartialEq for Cell {
    fn eq(&self, other: &Self) -> bool {
        self.u.eq(&other.u)
    }
}

impl Eq for Cell {}

impl PartialOrd for Cell {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        // Reverse ordering so pop() returns the smallest item
        other.u.partial_cmp(&self.u)
    }
}

impl Ord for Cell {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(&other).unwrap()
    }
}

/// Fast Marching Methodを適用してディスタンスマップを作成
///
/// `array` にはFMMを適用する対象のグリッド、`slowness` には各セルの通過に要する時間を指定します。
/// `array` の境界部分には 0.0 を、それ以外の初期値には [UNSET] を指定します。
/// `slowness` の障害物など通過できないセルには、[f32::INFINITY] を指定します。
pub(crate) fn apply_fmm(array: &mut ArrayRef2<f32>, slowness: &ArrayRef2<f32>) {
    let dim = array.dim();
    let mut fixed = Array2::from_elem(dim, false);

    let index_add = |index: (usize, usize), delta: (isize, isize)| match (
        index.0.checked_add_signed(delta.0),
        index.1.checked_add_signed(delta.1),
    ) {
        (Some(y), Some(x)) if y < dim.0 && x < dim.1 => Some((y, x)),
        _ => None,
    };

    let mut heap = BinaryHeap::new();

    for (index, &u) in array.indexed_iter() {
        if u == 0.0 {
            heap.push(Cell::new(u, index));
        }
    }

    while let Some(Cell { index, .. }) = heap.pop() {
        if fixed[index] {
            continue;
        }

        fixed[index] = true;

        for delta in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let Some(index_n) = index_add(index, delta) else {
                continue;
            };

            if fixed[index_n] {
                continue;
            }

            let n = slowness[index_n];
            if n.is_infinite() {
                continue;
            }

            let neighbor = |delta: (isize, isize)| {
                index_add(index_n, delta).map(|i| array[i]).unwrap_or(UNSET)
            };

            let ux = neighbor((-1, 0)).min(neighbor((1, 0)));
            let uy = neighbor((0, -1)).min(neighbor((0, 1)));

            let u_candidate = if ux == UNSET {
                uy + n
            } else if uy == UNSET {
                ux + n
            } else {
                let sq = 2.0 * n * n - (ux - uy).powi(2);
                if sq >= 0.0 {
                    (ux + uy + sq.sqrt()) * 0.5
                } else {
                    ux.min(uy) + n
                }
            };

            if u_candidate < array[index_n] {
                array[index_n] = u_candidate;
                heap.push(Cell::new(u_candidate, index_n));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ndarray::s;

    use super::*;

    #[test]
    fn test_fmm() {
        let shape = (10, 10);
        let mut field = Array2::from_elem(shape, UNSET);
        field.slice_mut(s![4..6, 4..6]).fill(0.0);

        let mut slowness = Array2::from_elem(shape, 1.0);
        slowness.slice_mut(s![2, ..]).fill(f32::INFINITY);
        slowness.slice_mut(s![.., 2]).fill(f32::INFINITY);

        apply_fmm(&mut field, &slowness);

        println!("{field:?}");
    }
}
