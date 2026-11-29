use std::env;
use std::path::Path;

mod save;
mod editor;

fn main() -> Result<(), std::io::Error> {
    // Get the user's arguments
    let args: Vec<String> = env::args().collect();

    // Check if an argument was provided
    let Some(filename) = args.get(1) else {
        println!("Please select a file to edit");
        return Ok(());
    }; 

    // Create the path from the user's arguments
    let path: &Path = Path::new(filename);
    
    if let Err(message) = editor::editor(path) {
        println!("{}", message)
    }

    Ok(())
}