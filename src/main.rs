use clap::Parser;
use prettytable::{cell, row, Table};
use serde::Deserialize;
use std::fs::File;

/// Step 1: Define command-line arguments using clap
#[derive(Parser)]
#[command(name = "Robotics Curriculum Generator")]
#[command(author = "Samuel Akande")]
#[command(version = "1.0")]
#[command(about = "Generates a robotics curriculum for different class levels")]
struct Args {
    /// The class level (e.g., jss1, ss1)
    #[arg(short, long)]
    level: String,
}

/// Step 2: Define the structure of each curriculum item
#[derive(Debug, Deserialize)]
struct CurriculumItem {
    week: u8,
    topic: String,
}

/// Step 3: Load the curriculum from a JSON file
fn load_curriculum(level: &str) -> Result<Vec<CurriculumItem>, Box<dyn std::error::Error>> {
    let file_path = format!("data/{}.json", level); // e.g., "data/jss1.json"
    let file = File::open(&file_path)?; // Open the file
    let curriculum: Vec<CurriculumItem> = serde_json::from_reader(file)?; // Convert JSON to Rust Vec
    Ok(curriculum)
}

/// Step 4: Display the curriculum in a nice terminal table
fn display_curriculum(curriculum: &[CurriculumItem]) {
    let mut table = Table::new();
    table.add_row(row!["Week", "Topic"]); // Header row
    for item in curriculum {
        table.add_row(row![item.week, item.topic]); // Add each curriculum entry
    }
    table.printstd(); // Print the table
}

/// Step 5: Export the curriculum as a CSV file
fn export_to_csv(
    curriculum: &[CurriculumItem],
    level: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let file_path = format!("{}_curriculum.csv", level); // Output filename
    let mut writer = csv::Writer::from_path(&file_path)?; // Create file writer
    writer.write_record(&["Week", "Topic"])?; // Write header
    for item in curriculum {
        writer.write_record(&[item.week.to_string(), item.topic.clone()])?; // Write each row
    }
    writer.flush()?; // Finalize writing
    println!("✅ Curriculum exported to {file_path}");
    Ok(())
}

/// Step 6: Main function
fn main() {
    let args = Args::parse(); // Get command-line args

    match load_curriculum(&args.level) {
        Ok(curriculum) => {
            println!("\n📚 Curriculum for {}:\n", args.level.to_uppercase());
            display_curriculum(&curriculum);

            println!("\n📤 Exporting to CSV...");
            if let Err(e) = export_to_csv(&curriculum, &args.level) {
                eprintln!("❌ Error exporting: {e}");
            }
        }
        Err(e) => {
            eprintln!("❌ Could not load curriculum for '{}': {e}", args.level);
        }
    }
}
