//! kbflow — terminal kanban that reflows like a waterfall.

mod app;
mod board;
mod layout;
mod tui;

use anyhow::{Context, Result};
use std::path::PathBuf;

fn board_path() -> PathBuf {
    std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let data = std::env::var("XDG_DATA_HOME").unwrap_or_else(|_| {
                format!("{}/.local/share", std::env::var("HOME").unwrap_or_default())
            });
            PathBuf::from(data).join("kbflow/board.md")
        })
}

fn main() -> Result<()> {
    let path = board_path();
    let md = std::fs::read_to_string(&path).unwrap_or_default();
    let mut a = app::App::load(&md);
    tui::run(&mut a, &path).context("tui crashed")?;
    // persist on exit
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, a.board.to_markdown())?;
    Ok(())
}
