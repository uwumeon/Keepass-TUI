use std::{
    env,
    error::Error,
    fs::File,
    io::{self, Write},
    path::PathBuf,
};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{
        self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen,
    },
};
use keepass::{DatabaseKey, db::Database};
use zeroize::Zeroize;

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("Usage: keepass-tui <database.kdbx>")?;

    if !path.is_file() {
        return Err(format!("Database file not found: {}", path.display()).into());
    }

    println!("KeePass-TUI");
    println!("Database: {}", path.display());

    let mut password = rpassword::prompt_password("Master password: ")?;
    let key = DatabaseKey::new().with_password(&password);
    password.zeroize();

    let mut file = File::open(&path)?;
    let database = Database::open(&mut file, key)?;

    let mut rows = Vec::new();
    let root = database.root();

    rows.push(format!("Group: {}", root.name));
    for group in root.groups() {
        rows.push(format!("[Group] {}", group.name));
    }
    for entry in root.entries() {
        let title = entry.get_title().unwrap_or("(untitled)");
        rows.push(format!("[Entry] {title}"));
    }

    if rows.is_empty() {
        rows.push("This database is empty.".to_string());
    }

    run_tui(&path, &rows)?;
    Ok(())
}

fn run_tui(path: &PathBuf, rows: &[String]) -> Result<(), Box<dyn Error>> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let result = (|| -> Result<(), Box<dyn Error>> {
        let mut selected = 0usize;

        loop {
            draw(&mut stdout, path, rows, selected)?;

            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Up | KeyCode::Char('k') => {
                        selected = selected.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        if selected + 1 < rows.len() {
                            selected += 1;
                        }
                    }
                    _ => {}
                }
            }
        }

        Ok(())
    })();

    // Always restore the user's terminal after leaving the TUI.
    let restore_result = execute!(stdout, Show, LeaveAlternateScreen)
        .and_then(|_| terminal::disable_raw_mode());

    result?;
    restore_result?;
    Ok(())
}

fn draw(
    stdout: &mut io::Stdout,
    path: &PathBuf,
    rows: &[String],
    selected: usize,
) -> io::Result<()> {
    let (width, height) = terminal::size()?;
    queue!(stdout, MoveTo(0, 0), Clear(ClearType::All))?;

    queue!(
        stdout,
        SetAttribute(Attribute::Bold),
        Print(" KeePass-TUI "),
        SetAttribute(Attribute::Reset),
        Print(" — read-only preview\r\n"),
        Print(format!(" {}\r\n\r\n", path.display())),
        Print(" Navigate: ↑/↓ or j/k    Quit: q / Esc\r\n"),
        Print(" ─".repeat(width.saturating_sub(1) as usize)),
        Print("\r\n"),
    )?;

    let visible_height = height.saturating_sub(7) as usize;
    let start = selected.saturating_sub(visible_height.saturating_sub(1));
    let end = rows.len().min(start + visible_height);

    for (index, row) in rows.iter().enumerate().take(end).skip(start) {
        if index == selected {
            queue!(
                stdout,
                SetAttribute(Attribute::Reverse),
                Print(format!(" > {row}")),
                SetAttribute(Attribute::Reset),
            )?;
        } else {
            queue!(stdout, Print(format!("   {row}")))?;
        }
        queue!(stdout, Print("\r\n"))?;
    }

    queue!(stdout, MoveTo(0, height.saturating_sub(1)))?;
    stdout.flush()
}
