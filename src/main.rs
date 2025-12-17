use clap::Parser;
use std::{collections::HashMap, fs};

use crate::{formatter::Format, parser::ContentType};

mod differ;
mod formatter;
mod formatters;
mod parser;
mod record;

/// Compares two configuration files and shows a difference.
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Output format
    #[arg(short, long, value_enum, default_value_t = Format::STYLISH)]
    format: Format,

    filepath1: String,
    filepath2: String,
}

fn main() {
    let args = Args::parse();

    let content1 = match fs::read_to_string(&args.filepath1) {
        Ok(content) => {
            let content_type = get_content_type(&args.filepath1);
            parser::parse_content(content, content_type)
        }
        Err(_) => HashMap::new(),
    };

    let content2 = match fs::read_to_string(&args.filepath2) {
        Ok(content) => {
            let content_type = get_content_type(&args.filepath2);
            parser::parse_content(content, content_type)
        }
        Err(_) => HashMap::new(),
    };

    let diff = differ::compare(&content1, &content2);
    let formatted_diff = formatter::render(&args.format, diff);
    println!("\n{}", formatted_diff);
}

fn get_content_type(filepath: &String) -> ContentType {
    if filepath.ends_with(".json") {
        return ContentType::JSON;
    }
    ContentType::YAML
}
