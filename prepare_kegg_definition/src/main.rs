
use std::fs::File;
use std::io::{self, BufRead};
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use clap::Parser;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Input KEGG module dump file from the FTP server
    #[arg(short, long)]
    module: PathBuf,

    /// Output TSV file with module name and definition
    #[arg(short, long)]
    output: PathBuf,
}

fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let module_filename = args.module;
    let output_filename = args.output;
    let mut output_file = File::create(output_filename)?;
    let mut module_identifier: Option<String> = None;
    let mut on_definition: bool = false;
    let mut definition: String = String::new();
    if let Ok(lines) = read_lines(module_filename) {
        for line in lines.map_while(Result::ok) {
            if line.len() > 12 {
                let key = &line[..12];
                let value = &line[12..];
                if key.starts_with("ENTRY") {
                    let mut identifier_part = value.split(" ");
                    let identifier: String = identifier_part.next().expect("ENTRY is followed by at least entry name").to_string();
                    module_identifier = Some(identifier);
                } else if key.starts_with("DEFINITION") {
                    definition = String::new();
                    on_definition = true;
                    definition.push_str(&value);
                } else if key.starts_with(" ") && on_definition {
                    definition.push(' ');
                    definition.push_str(&value);
                } else {
                    on_definition = false;
                }
            } else if line.starts_with("///") {
                if let Some(identifier) = &module_identifier {
                    writeln!(output_file, "{}\t{}", identifier, definition.clone())?;
                    module_identifier = None;
                }
            }
        }
    }
    Ok(())
}

// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
