use clap::Parser;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use word_counter::count;

/// A simple CLI to count lines, words, and characters in a file.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// The path to the file to analyze
    #[arg(required = true)]
    file_path: PathBuf,
}

fn main() -> Result<(), Box<dyn Error>> {
    // Parse command-line arguments
    let cli = Cli::parse();

    // Get the file path and ensure it's a valid string for display
    let file_path_str = cli.file_path.to_str().ok_or("Invalid file path")?;

    // Read the file contents into a string
    // The '?' operator will propagate any errors, exiting the function early.
    let contents = fs::read_to_string(&cli.file_path)?;

    // Call the library function to perform the counting
    let counts = count(&contents);

    // Print the results in a formatted table
    println!("{:>10} {:>10} {:>10} {}", "Lines", "Words", "Chars", "File");
    println!(
        "{:>10} {:>10} {:>10} {}",
        counts.lines, counts.words, counts.chars, file_path_str
    );

    // Return Ok to indicate success
    Ok(())
}
