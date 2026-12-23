//! The "waterfall" core: columns wrap onto grid rows instead of being cut.
//! Pure function, fully tested.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub col: usize, // column index
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}

/// Arrange `n` columns into a grid that always fits `width × height`.
/// `min_w` is the narrowest readable column. Columns beyond one row wrap
/// downward (waterfall), never overflow horizontally.
pub fn reflow(width: u16, height: u16, n: usize, min_w: u16) -> Vec<Cell> {
    if n == 0 || width == 0 || height == 0 {
        return vec![];
    }
    let per_row = ((width / min_w).max(1) as usize).min(n);
    let rows = n.div_ceil(per_row);
    let w = width / per_row as u16;
    let h = height / rows as u16;
    (0..n)
        .map(|i| {
            let row = i / per_row;
            let pos = i % per_row;
            Cell {
                col: i,
                x: pos as u16 * w,
                y: row as u16 * h,
                w,
                h,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cols(cells: &[Cell]) -> Vec<usize> {
        cells.iter().map(|c| c.col).collect()
    }

    #[test]
    fn wide_terminal_one_row() {
        // 200 wide, min 24 → up to 8 per row; 3 columns all fit in row 0
        let cells = reflow(200, 30, 3, 24);
        assert_eq!(cols(&cells), vec![0, 1, 2]);
        assert!(cells.iter().all(|c| c.y == 0));
        assert_eq!(cells[0].w, 66); // 200/3
    }

    #[test]
    fn medium_wraps_to_two_rows() {
        // 100 wide / 24 → 4 per row; 6 columns → 4 + 2 waterfall
        let cells = reflow(100, 40, 6, 24);
        assert_eq!(cols(&cells), vec![0, 1, 2, 3, 4, 5]);
        let ys: Vec<u16> = cells.iter().map(|c| c.y).collect();
        assert_eq!(ys, vec![0, 0, 0, 0, 20, 20]); // rows = 2, h = 20
    }

    #[test]
    fn narrow_stacks_single_column() {
        let cells = reflow(40, 30, 3, 24);
        assert_eq!(cells.len(), 3);
        assert!(cells.iter().all(|c| c.w == 40));
        assert_eq!(cells[0].y, 0);
        assert_eq!(cells[1].y, 10); // h = 30/3
        assert_eq!(cells[2].y, 20);
    }

    #[test]
    fn fewer_columns_than_fit_never_wrap() {
        let cells = reflow(200, 30, 2, 24);
        assert!(cells.iter().all(|c| c.y == 0));
        assert_eq!(cells[0].w, 100);
    }

    #[test]
    fn degenerate_inputs() {
        assert!(reflow(0, 30, 3, 24).is_empty());
        assert!(reflow(100, 0, 3, 24).is_empty());
        assert!(reflow(100, 30, 0, 24).is_empty());
    }
}
