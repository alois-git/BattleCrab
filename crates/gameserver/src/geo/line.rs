//! Port of `util/LinePointIterator`, the Bresenham-style cell walker that the geo
//! engine uses for its movement checks.
//!
//! It is not an `Iterator`: [`advance`](LinePointIterator::advance) only says
//! whether it moved, and the caller then reads `x()` and `y()`.

/// `util/LinePointIterator`: walks geo cells from src to dst in 2D. The first
/// [`advance`](Self::advance) yields the source point itself.
pub struct LinePointIterator {
    src_x: i32,
    src_y: i32,
    dst_x: i32,
    dst_y: i32,
    dx: i64,
    dy: i64,
    sx: i64,
    sy: i64,
    error: i64,
    first: bool,
}

impl LinePointIterator {
    pub fn new(src_x: i32, src_y: i32, dst_x: i32, dst_y: i32) -> Self {
        let dx = (dst_x as i64 - src_x as i64).abs();
        let dy = (dst_y as i64 - src_y as i64).abs();
        Self {
            src_x,
            src_y,
            dst_x,
            dst_y,
            dx,
            dy,
            sx: if src_x < dst_x { 1 } else { -1 },
            sy: if src_y < dst_y { 1 } else { -1 },
            error: if dx >= dy { dx / 2 } else { dy / 2 },
            first: true,
        }
    }

    /// Step to the next cell along the line, or report that the destination
    /// has been reached. Read the position off `x()`/`y()` after each `true`.
    pub fn advance(&mut self) -> bool {
        if self.first {
            self.first = false;
            return true;
        }
        if self.dx >= self.dy {
            if self.src_x != self.dst_x {
                self.src_x += self.sx as i32;
                self.error += self.dy;
                if self.error >= self.dx {
                    self.src_y += self.sy as i32;
                    self.error -= self.dx;
                }
                return true;
            }
        } else if self.src_y != self.dst_y {
            self.src_y += self.sy as i32;
            self.error += self.dx;
            if self.error >= self.dy {
                self.src_x += self.sx as i32;
                self.error -= self.dy;
            }
            return true;
        }
        false
    }

    pub fn x(&self) -> i32 {
        self.src_x
    }

    pub fn y(&self) -> i32 {
        self.src_y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 2D iterator must start at the source, end exactly on the
    /// destination, and step one cell per `advance()` along the driving axis.
    #[test]
    fn line_2d_walks_from_src_to_dst() {
        let mut it = LinePointIterator::new(0, 0, 5, 2);
        let mut points = Vec::new();
        while it.advance() {
            points.push((it.x(), it.y()));
        }
        assert_eq!(points.first(), Some(&(0, 0)));
        assert_eq!(points.last(), Some(&(5, 2)));
        assert_eq!(points.len(), 6, "x-major line yields dx+1 points");
        for w in points.windows(2) {
            assert_eq!((w[1].0 - w[0].0).abs(), 1, "x advances every step");
            assert!((w[1].1 - w[0].1).abs() <= 1);
        }
    }

    /// Degenerate line: a single point, yielded exactly once.
    #[test]
    fn line_2d_single_point() {
        let mut it = LinePointIterator::new(3, 4, 3, 4);
        assert!(it.advance());
        assert_eq!((it.x(), it.y()), (3, 4));
        assert!(!it.advance());
    }
}
