use glam::Vec2;
use ndarray::ArrayRef2;

/// Rasterizes a line segment from `a` to `b` into a 2D array using Bresenham's algorithm.
/// `a` and `b` are in pixel coordinates, where x maps to columns and y maps to rows.
pub fn rasterize_line<T: Clone>(array: &mut ArrayRef2<T>, a: Vec2, b: Vec2, value: T) {
    let nrows = array.shape()[0] as isize;
    let ncols = array.shape()[1] as isize;

    if nrows == 0 || ncols == 0 {
        return;
    }

    let mut x = a.x.floor() as isize;
    let mut y = a.y.floor() as isize;
    let x1 = b.x.floor() as isize;
    let y1 = b.y.floor() as isize;

    let dx = (x1 - x).abs();
    let dy = (y1 - y).abs();
    let sx = if x < x1 { 1 } else { -1 };
    let sy = if y < y1 { 1 } else { -1 };
    let mut err = dx - dy;

    loop {
        if x >= 0 && x < ncols && y >= 0 && y < nrows {
            array[[y as usize, x as usize]] = value.clone();
        }

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
    }
}

/// Rasterizes a filled rectangle into a 2D array.
/// `min` and `max` are the corner coordinates in pixel space, where x maps to columns and y maps to rows.
pub fn rasterize_rect<T: Clone>(array: &mut ArrayRef2<T>, min: Vec2, max: Vec2, value: T) {
    let nrows = array.shape()[0] as isize;
    let ncols = array.shape()[1] as isize;

    if nrows == 0 || ncols == 0 {
        return;
    }

    // Cell (col, row) covers [col, col+1) x [row, row+1).
    // Overlaps with [min, max] if col < max.x AND col+1 > min.x (and same for y).
    let col_start = min.x.floor() as isize;
    let col_end = max.x.ceil() as isize - 1;
    let row_start = min.y.floor() as isize;
    let row_end = max.y.ceil() as isize - 1;

    if col_end < 0 || col_start >= ncols || row_end < 0 || row_start >= nrows {
        return;
    }

    let col_min = col_start.max(0) as usize;
    let col_max = col_end.min(ncols - 1) as usize;
    let row_min = row_start.max(0) as usize;
    let row_max = row_end.min(nrows - 1) as usize;

    for row in row_min..=row_max {
        for col in col_min..=col_max {
            array[[row, col]] = value.clone();
        }
    }
}

/// Rasterizes a filled circle into a 2D array.
/// `center` and `radius` are in pixel coordinates, where x maps to columns and y maps to rows.
pub fn rasterize_circle<T: Clone>(array: &mut ArrayRef2<T>, center: Vec2, radius: f32, value: T) {
    let shape = array.shape();
    let nrows = shape[0];
    let ncols = shape[1];

    if nrows == 0 || ncols == 0 {
        return;
    }

    let col_start = (center.x - radius).floor() as isize;
    let col_end = (center.x + radius).ceil() as isize;
    let row_start = (center.y - radius).floor() as isize;
    let row_end = (center.y + radius).ceil() as isize;

    // Circle is completely outside the array
    if col_end < 0 || col_start >= ncols as isize || row_end < 0 || row_start >= nrows as isize {
        return;
    }

    let col_min = col_start.max(0) as usize;
    let col_max = col_end.min(ncols as isize - 1) as usize;
    let row_min = row_start.max(0) as usize;
    let row_max = row_end.min(nrows as isize - 1) as usize;

    for row in row_min..=row_max {
        for col in col_min..=col_max {
            // Minimum distance from cell rectangle [col, col+1) x [row, row+1) to center.
            let dx = (col as f32 - center.x)
                .max(center.x - (col as f32 + 1.0))
                .max(0.0);
            let dy = (row as f32 - center.y)
                .max(center.y - (row as f32 + 1.0))
                .max(0.0);
            if dx * dx + dy * dy <= radius * radius {
                array[[row, col]] = value.clone();
            }
        }
    }
}

/// Rasterizes a filled polygon into a 2D array using the scanline algorithm.
/// `vertices` are in pixel coordinates, where x maps to columns and y maps to rows.
/// The polygon is assumed to be simple (non-self-intersecting).
pub fn rasterize_polygon<T: Clone>(array: &mut ArrayRef2<T>, vertices: Vec<Vec2>, value: T) {
    if vertices.len() < 3 {
        return;
    }

    let nrows = array.shape()[0];
    let ncols = array.shape()[1];

    if nrows == 0 || ncols == 0 {
        return;
    }

    let y_min = vertices.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
    let y_max = vertices
        .iter()
        .map(|v| v.y)
        .fold(f32::NEG_INFINITY, f32::max);

    let row_min = (y_min.floor() as isize).max(0) as usize;
    let row_max = (y_max.ceil() as isize - 1).min(nrows as isize - 1) as usize;

    let n = vertices.len();

    for row in row_min..=row_max {
        let y = row as f32;
        let mut intersections: Vec<f32> = Vec::new();

        for i in 0..n {
            let a = vertices[i];
            let b = vertices[(i + 1) % n];

            // Skip horizontal edges
            if (a.y - b.y).abs() < f32::EPSILON {
                continue;
            }

            let y_low = a.y.min(b.y);
            let y_high = a.y.max(b.y);

            // Include lower endpoint, exclude upper to avoid double-counting vertices
            if y >= y_low && y < y_high {
                let t = (y - a.y) / (b.y - a.y);
                intersections.push(a.x + t * (b.x - a.x));
            }
        }

        intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());

        // Fill between each pair of intersections (even-odd rule)
        for chunk in intersections.chunks(2) {
            if chunk.len() == 2 {
                let col_min = (chunk[0].floor() as isize).max(0) as usize;
                let col_max = (chunk[1].ceil() as isize - 1).min(ncols as isize - 1) as usize;
                for col in col_min..=col_max {
                    array[[row, col]] = value.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::vec2;
    use ndarray::Array2;

    use super::*;

    #[test]
    fn test_rasterize_line() {
        let mut array = Array2::from_elem((9, 9), 0);
        rasterize_line(&mut array, vec2(3.5, 6.0), vec2(9.0, 3.0), 1);

        dbg!(&array);
    }

    #[test]
    fn test_rasterize_rect() {
        let mut array = Array2::from_elem((9, 9), 0);
        rasterize_rect(&mut array, vec2(0.8, 2.0), vec2(3.0, 4.4), 1);

        dbg!(&array);
    }

    #[test]
    fn test_rasterize_circle() {
        let mut array = Array2::from_elem((9, 9), 0);
        rasterize_circle(&mut array, vec2(5.0, 4.0), 3.0, 1);

        dbg!(&array);
    }
}
