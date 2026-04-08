use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, Write};
use std::path::Path;

use clap::Parser;

mod module;
mod cli;

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}


fn main() -> std::io::Result<()> {
    let args = cli::Cli::parse();
    // Read the set of KEGG orthology KO identifiers
    let mut ko_set: HashSet<String> = HashSet::new(); 
    if let Ok(lines) = read_lines(args.ko_list) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines.map_while(Result::ok) {
            ko_set.insert(line);
        }
    }
    let output_filename = args.output;
    let mut output_file: File = File::create(output_filename)?;
    if let Ok(lines) = read_lines(args.ko_definitions) {
        for line in lines.map_while(Result::ok) {
            let mut parts = line.split("\t");
            let module_identifier = parts.next().expect("Expect a module identifier").to_string();
            let module_definition = parts.next().expect("Expect a module definition").to_string();
            if module::evaluate::match_kegg_module(&ko_set, &module_definition) {
                writeln!(output_file, "{}", module_identifier)?;
            }
        }
    }
    Ok(())
}
