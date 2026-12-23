//! Markdown-backed board model: `## Column` headers + `- [ ]` tasks.

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub title: String,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Board {
    pub columns: Vec<Column>,
}

impl Board {
    /// Parse board markdown. Anything that isn't a `## ` header or `- [ ]/[x]`
    /// task line is ignored, so the file stays friendly to hand editing.
    pub fn parse(md: &str) -> Board {
        let mut board = Board::default();
        for line in md.lines() {
            if let Some(title) = line.strip_prefix("## ") {
                board.columns.push(Column {
                    title: title.trim().into(),
                    tasks: vec![],
                });
            } else if let Some(rest) = line.strip_prefix("- [ ] ") {
                if let Some(col) = board.columns.last_mut() {
                    col.tasks.push(Task {
                        text: rest.into(),
                        done: false,
                    });
                }
            } else if let Some(rest) = line.strip_prefix("- [x] ")
                && let Some(col) = board.columns.last_mut()
            {
                col.tasks.push(Task {
                    text: rest.into(),
                    done: true,
                });
            }
        }
        board
    }

    /// Serialize back to markdown (roundtrip-stable).
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        for col in &self.columns {
            out.push_str(&format!("## {}\n\n", col.title));
            for t in &col.tasks {
                out.push_str(&format!(
                    "- [{}] {}\n",
                    if t.done { 'x' } else { ' ' },
                    t.text
                ));
            }
            out.push('\n');
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "## Todo\n\n- [ ] alpha\n- [x] beta\n\n## Doing\n\n- [ ] gamma\n\n";

    #[test]
    fn parse_columns_and_tasks() {
        let b = Board::parse(SAMPLE);
        assert_eq!(b.columns.len(), 2);
        assert_eq!(b.columns[0].title, "Todo");
        assert_eq!(b.columns[0].tasks.len(), 2);
        assert!(b.columns[0].tasks[1].done);
        assert_eq!(b.columns[1].tasks[0].text, "gamma");
    }

    #[test]
    fn roundtrip_stable() {
        assert_eq!(Board::parse(SAMPLE).to_markdown(), SAMPLE);
    }

    #[test]
    fn tasks_before_any_header_are_ignored() {
        let b = Board::parse("- [ ] orphan\n## Col\n- [ ] kept\n");
        assert_eq!(b.columns.len(), 1);
        assert_eq!(b.columns[0].tasks.len(), 1);
    }

    #[test]
    fn empty_and_header_only() {
        assert!(Board::parse("").columns.is_empty());
        assert_eq!(Board::parse("## Solo\n").columns[0].tasks.len(), 0);
    }
}
