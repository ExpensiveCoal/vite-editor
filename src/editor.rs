use std::{io::{Stdout, stdout}, path::{Path, PathBuf}};
use crossterm::{
    cursor::{ MoveLeft, MoveRight, MoveTo, MoveToColumn},
    event::{self, Event, KeyCode, KeyModifiers, EnableMouseCapture, DisableMouseCapture},
    execute,
    terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

pub fn editor(path: &Path) -> Result<(), std::io::Error> {
    // Put the CLI in raw mode
    enable_raw_mode()?;

    // Clear the CLI
    execute!(
        std::io::stdout(),
        Clear(ClearType::All),
        MoveTo(0, 0),
        EnableMouseCapture
    )?;

    // Print the head of the editor
    print_head(path)?;

    // Sart the editor 
    editor_loop(path, String::new())?;

    execute!(
        std::io::stdout(),
        DisableMouseCapture
    )?;

    // Restore normal terminal mode
    disable_raw_mode()?;

    Ok(())
}


fn print_head(path: &Path ) -> Result<(), std::io::Error> {
    // Tries to get the full file path
    let display_path: PathBuf = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let path_string: String = display_path.display().to_string();

    print!("{}", path_string);

    execute!(
        stdout(),
        MoveTo(0, 1)
    )?;

    print!("{}", "#".repeat(path_string.chars().count()));

    execute!(
        stdout(),
        MoveTo(0, 2)
    )?;

    Ok(())
}


fn editor_loop(path: &Path, mut text: String) -> Result<(), std::io::Error> {
    let mut stdout: Stdout = std::io::stdout();
    let mut mouse_string_position: usize = 0;
    let mut mouse_colum_position_max: usize = 0;

    loop {
        // Execute if a key is pressed
        if let Event::Key(key) = event::read()? {
            // Execute if control key was pressed
            if key.modifiers.contains(KeyModifiers::CONTROL) {

                match key.code {
                    // Leave editor without saving
                    KeyCode::Char('x') => {
                        // Clear the CLI
                        execute!(
                            std::io::stdout(),
                            Clear(ClearType::All),
                            MoveTo(0, 0)
                        )?;

                        break;
                    }

                    // Leave editor and save
                    KeyCode::Char('o') => {
                        crate::save::save(path, text)?;

                        // Clear the CLI
                        execute!(
                            std::io::stdout(),
                            Clear(ClearType::All),
                            MoveTo(0, 0)
                        )?;

                        print!("successfully saved: {}", path.display());
                        break;
                    }

                    _ => continue,
                }
            }

            match key.code {
                // Check if a char was pressed
                KeyCode::Char(c) => {
                    // Put it in the string
                    text.push(c);
                    // Print the char in the CLI
                    print!("{}", c);
                    // Update the CLI
                    execute!(
                        stdout
                    )?;

                    mouse_colum_position_max += 1;
                    mouse_string_position += 1;   
                }

                KeyCode::Enter => {
                    // Create a new line
                    text.push('\n');

                    // Move cursor to a new line
                    execute!(
                        stdout,
                        MoveToColumn(0),
                        crossterm::cursor::MoveDown(1)
                    )?;

                    mouse_colum_position_max = 0;
                    mouse_string_position += 1;
                }

                KeyCode::Backspace => {
                    // Delete last char
                    if mouse_string_position > 0 {
                        text.remove(mouse_string_position -1);
                        execute!(
                            stdout,
                            MoveLeft(1),
                            crossterm::style::Print(" "),
                            MoveLeft(1)
                        )?;

                        mouse_string_position -= 1;
                        mouse_colum_position_max -= 1;   
                    }
                }

                KeyCode::Left => {
                    if mouse_string_position > 0 {
                        execute!(
                        stdout,
                        MoveLeft(1)
                        )?;

                        mouse_string_position -= 1;
                    }
                }

                KeyCode::Right => {
                    if mouse_string_position <= mouse_colum_position_max {
                        execute!(
                            stdout,
                            MoveRight(1)
                        )?;

                        mouse_string_position += 1;
                    }
                }
                _ => {}
            }
        }
    }

    Ok(())
}