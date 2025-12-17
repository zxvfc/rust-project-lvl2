use clap::ValueEnum;

use crate::formatters;
use crate::record::Record;

#[derive(Clone, ValueEnum)]
pub enum Format {
    STYLISH,
    PLAIN,
    JSON,
}

pub fn render(format: &Format, diff: Vec<Record>) -> String {
    match format {
        Format::STYLISH => formatters::stylish_formatter::format_diff(diff, 1, true),
        Format::PLAIN => formatters::plain_formatter::format_diff(diff),
        Format::JSON => formatters::json_formatter::format_diff(diff),
    }
}
