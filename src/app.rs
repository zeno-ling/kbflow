//! Application state and vim-style actions. No rendering, no I/O — testable.

use crate::board::{Board, Task};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cursor {
    pub col: usize,
    pub task: usize,
}

#[derive(Debug)]
pub struct App {
    pub board: Board,
    pub cursor: Cursor,
}

impl App {
    pub fn load(md: &str) -> App {
        let mut app = App {
            board: Board::parse(md),
            cursor: Cursor { col: 0, task: 0 },
        };
        app.clamp_cursor();
        app
    }

    fn clamp_cursor(&mut self) {
        if self.board.columns.is_empty() {
            self.cursor = Cursor { col: 0, task: 0 };
            return;
        }
        self.cursor.col = self.cursor.col.min(self.board.columns.len() - 1);
        let len = self.board.columns[self.cursor.col].tasks.len();
        self.cursor.task = if len == 0 {
            0
        } else {
            self.cursor.task.min(len - 1)
        };
    }

    // h/l wrap around columns — the board is a ring.
    pub fn move_left(&mut self) {
        if self.board.columns.is_empty() {
            return;
        }
        self.cursor.col =
            (self.cursor.col + self.board.columns.len() - 1) % self.board.columns.len();
        self.clamp_cursor();
    }

    pub fn move_right(&mut self) {
        if self.board.columns.is_empty() {
            return;
        }
        self.cursor.col = (self.cursor.col + 1) % self.board.columns.len();
        self.clamp_cursor();
    }

    pub fn move_up(&mut self) {
        if self.cursor.task > 0 {
            self.cursor.task -= 1;
        }
    }

    pub fn move_down(&mut self) {
        let Some(col) = self.board.columns.get(self.cursor.col) else {
            return;
        };
        let len = col.tasks.len();
        if self.cursor.task + 1 < len {
            self.cursor.task += 1;
        }
    }

    pub fn add_task(&mut self, text: &str) {
        if self.board.columns.is_empty() {
            return;
        }
        self.board.columns[self.cursor.col].tasks.push(Task {
            text: text.into(),
            done: false,
        });
        self.cursor.task = self.board.columns[self.cursor.col].tasks.len() - 1;
    }

    pub fn delete_task(&mut self) {
        let Some(col) = self.board.columns.get_mut(self.cursor.col) else {
            return;
        };
        if col.tasks.is_empty() {
            return;
        }
        col.tasks.remove(self.cursor.task);
        self.clamp_cursor();
    }

    pub fn toggle_done(&mut self) {
        if let Some(t) = self
            .board
            .columns
            .get_mut(self.cursor.col)
            .and_then(|c| c.tasks.get_mut(self.cursor.task))
        {
            t.done = !t.done;
        }
    }

    /// Move the selected card to the neighbouring column (H/L).
    pub fn move_task_horizontal(&mut self, dir: isize) {
        let n = self.board.columns.len() as isize;
        if n < 2 {
            return;
        }
        let task = self.board.columns[self.cursor.col]
            .tasks
            .remove(self.cursor.task);
        let target = (self.cursor.col as isize + dir).rem_euclid(n) as usize;
        self.board.columns[target].tasks.push(task);
        self.cursor.col = target;
        self.cursor.task = self.board.columns[target].tasks.len() - 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::load("## Todo\n\n- [ ] a\n- [ ] b\n- [ ] c\n\n## Doing\n\n- [ ] d\n\n")
    }

    #[test]
    fn cursor_starts_top_left_and_clamps() {
        assert_eq!(app().cursor, Cursor { col: 0, task: 0 });
    }

    #[test]
    fn columns_wrap_like_a_ring() {
        let mut a = app();
        a.move_right();
        assert_eq!(a.cursor.col, 1);
        a.move_right();
        assert_eq!(a.cursor.col, 0); // 2 columns → back to 0
        a.move_left();
        assert_eq!(a.cursor.col, 1);
    }

    #[test]
    fn moving_to_empty_column_clamps_task() {
        let mut a = App::load("## Todo\n\n- [ ] a\n\n## Empty\n\n");
        a.cursor.task = 5; // would be invalid in Empty
        a.move_right();
        assert_eq!((a.cursor.col, a.cursor.task), (1, 0));
    }

    #[test]
    fn move_down_stops_at_last_task() {
        let mut a = app();
        a.move_down();
        a.move_down();
        a.move_down();
        a.move_down();
        assert_eq!(a.cursor.task, 2);
    }

    #[test]
    fn add_selects_new_task() {
        let mut a = app();
        a.add_task("new");
        assert_eq!(a.cursor.task, 3);
        assert_eq!(a.board.columns[0].tasks[3].text, "new");
    }

    #[test]
    fn delete_and_toggle() {
        let mut a = app();
        a.toggle_done();
        assert!(a.board.columns[0].tasks[0].done);
        a.delete_task();
        assert_eq!(a.board.columns[0].tasks.len(), 2);
        assert_eq!(a.board.columns[0].tasks[0].text, "b");
    }

    #[test]
    fn move_task_to_next_column() {
        let mut a = app();
        a.move_task_horizontal(1);
        assert_eq!(a.cursor.col, 1);
        assert_eq!(a.board.columns[1].tasks.last().unwrap().text, "a");
        assert_eq!(a.board.columns[1].tasks[0].text, "d");
        assert_eq!(a.board.columns[0].tasks.len(), 2);
    }

    #[test]
    fn move_task_wraps_left_from_first() {
        let mut a = app();
        a.move_task_horizontal(-1);
        assert_eq!(a.cursor.col, 1);
        assert_eq!(a.board.columns[1].tasks.last().unwrap().text, "a");
    }

    #[test]
    fn save_load_roundtrip() {
        let a = app();
        let md = a.board.to_markdown();
        let b = App::load(&md);
        assert_eq!(b.board, a.board);
    }

    #[test]
    fn empty_board_never_panics() {
        let mut a = App::load("");
        a.move_left();
        a.move_right();
        a.move_down();
        a.move_up();
        a.delete_task();
        a.toggle_done();
        a.move_task_horizontal(1);
        assert!(a.board.columns.is_empty());
    }
}
