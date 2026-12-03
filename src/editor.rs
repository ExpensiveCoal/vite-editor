
use std::{
    io::{self, Stdout, Write},
    path::{Path, PathBuf}
};

use crossterm::{
    cursor::{MoveTo, Show},
    event::{
        self,
        Event,
        KeyCode,
        KeyModifiers,
        EnableMouseCapture,
        DisableMouseCapture,
    },
    execute,
    queue,
    style::Print,
    terminal::{
        Clear,
        ClearType,
        disable_raw_mode,
        enable_raw_mode,
        size,
    },
};

pub fn editor(path: &Path) -> Result<(), io::Error> {
    enable_raw_mode()?;

    let mut stdout = io::stdout();

    let result = (|| {
        execute!(
            stdout,
            Clear(ClearType::All),
            MoveTo(0, 0),
            EnableMouseCapture,
            Show
        )?;

        print_head(path)?;

        let text = vec![String::new()];

        editor_loop(path, text, &mut stdout)
    })();

    // Always restore terminal settings, even if the editor returns an error.
    let restore_result = execute!(
        stdout,
        DisableMouseCapture,
        Show,
        MoveTo(0, 0)
    );

    let raw_mode_result = disable_raw_mode();

    result?;
    restore_result?;
    raw_mode_result?;

    Ok(())
}

fn print_head(path: &Path) -> Result<(), io::Error> {
    let display_path: PathBuf = path
        .canonicalize()
        .unwrap_or_else(|_| path.to_path_buf());

    let path_string = display_path.display().to_string();

    let mut stdout = io::stdout();

    execute!(
        stdout,
        MoveTo(0, 0),
        Print(&path_string),
        MoveTo(0, 1),
        Print("#".repeat(path_string.chars().count())),
        MoveTo(0, 2)
    )?;

    Ok(())
}

fn editor_loop(
    path: &Path,
    mut text: Vec<String>,
    stdout: &mut Stdout,
) -> Result<(), io::Error> {

    let mut cursor_x: usize = 0;
    let mut cursor_y: usize = 0;

    loop {
        if let Event::Key(key) = event::read()? {

            // Handle CTRL shortcuts.
            if key.modifiers.contains(KeyModifiers::CONTROL) {
                match key.code {

                    // Exit without saving.
                    KeyCode::Char('x') => {
                        break;
                    }

                    // Save and exit.
                    KeyCode::Char('o') => {
                        let final_text = text.join("\n");

                        crate::save::save(path, final_text)?;

                        execute!(
                            stdout,
                            Clear(ClearType::All),
                            MoveTo(0, 0),
                            Print(format!(
                                "Successfully saved: {}",
                                path.display()
                            ))
                        )?;

                        break;
                    }

                    _ => continue,
                }
            }

            match key.code {

                // Insert a character.
                KeyCode::Char(c) => {
                    let line = &mut text[cursor_y];

                    line.insert(cursor_x, c);

                    cursor_x += c.len_utf8();
                }

                // Create a new line.
                KeyCode::Enter => {
                    let remaining = text[cursor_y].split_off(cursor_x);

                    cursor_y += 1;
                    cursor_x = 0;

                    text.insert(cursor_y, remaining);
                }

                // Delete a character or merge lines.
                KeyCode::Backspace => {

                    if cursor_x > 0 {
                        let previous_char = text[cursor_y][..cursor_x]
                            .char_indices()
                            .last()
                            .map(|(index, _)| index)
                            .unwrap();

                        text[cursor_y].remove(previous_char);

                        cursor_x = previous_char;

                    } else if cursor_y > 0 {

                        let current_line = text.remove(cursor_y);

                        cursor_y -= 1;
                        cursor_x = text[cursor_y].len();

                        text[cursor_y].push_str(&current_line);
                    }
                }

                // Move left.
                KeyCode::Left => {
                    if cursor_x > 0 {
                        cursor_x = text[cursor_y][..cursor_x]
                            .char_indices()
                            .last()
                            .map(|(index, _)| index)
                            .unwrap();

                    } else if cursor_y > 0 {
                        cursor_y -= 1;
                        cursor_x = text[cursor_y].len();
                    }
                }

                // Move right.
                KeyCode::Right => {
                    if cursor_x < text[cursor_y].len() {
                        cursor_x += text[cursor_y][cursor_x..]
                            .chars()
                            .next()
                            .unwrap()
                            .len_utf8();

                    } else if cursor_y + 1 < text.len() {
                        cursor_y += 1;
                        cursor_x = 0;
                    }
                }

                // Move up.
                KeyCode::Up => {
                    if cursor_y > 0 {
                        cursor_y -= 1;
                        cursor_x = cursor_x.min(text[cursor_y].len());
                    }
                }

                // Move down.
                KeyCode::Down => {
                    if cursor_y + 1 < text.len() {
                        cursor_y += 1;
                        cursor_x = cursor_x.min(text[cursor_y].len());
                    }
                }

                _ => {}
            }

            // Redraw the editor.
            redraw(
                stdout,
                &text,
                cursor_x,
                cursor_y,
            )?;
        }
    }

    Ok(())
}

fn redraw(
    stdout: &mut Stdout,
    text: &[String],
    cursor_x: usize,
    cursor_y: usize,
) -> Result<(), io::Error> {

    let (_, terminal_height) = size()?;

    // Build the complete text display.
    let display_text = text.join("\r\n");

    // Clear the editing area and redraw.
    queue!(
        stdout,
        MoveTo(0, 2),
        Clear(ClearType::FromCursorDown),
        Print(&display_text),
    )?;

    // Keep the cursor inside the visible terminal area.
    let screen_y = (cursor_y + 2).min(
        terminal_height.saturating_sub(1) as usize
    );

    queue!(
        stdout,
        MoveTo(
            cursor_x as u16,
            screen_y as u16
        )
    )?;

    stdout.flush()?;

    Ok(())
}
