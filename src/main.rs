use clap::Parser;
use std::io::prelude::*;
use std::io::BufReader;
use std::fs::File;
use std::string::String;
use colored::Colorize;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// file path
    #[arg(short, long)]
    path: String,

    /// search keyword
    #[arg(short, long)]
    search: String,
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let search_keyword = args.search;
    let path = args.path;
    println!(r#"Search "{}" in "{}""#, search_keyword, path);

    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        if line.contains(&search_keyword) {
            let highlighted = line.replace(&search_keyword, &search_keyword.blue().to_string());
            println!("Found in line {i}: {highlighted}");
        }
    }

    Ok(())
}
