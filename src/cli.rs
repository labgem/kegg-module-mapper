use std::path::PathBuf;

use clap::Parser;

/// A program to identify KEGG module from a set of KEGG orthology KO identifier
#[derive(Parser, Debug)]
#[command(version="0.1.0", about="Map KEGG KO list to a set of KEGG module, using the Boolean formula definition", long_about = None)]
pub struct Cli {
    /// KO list
    #[arg(short='i', long, value_name="KO_LIST", help="A list of KEGG KO, one identifier per line.")]
    pub ko_list: PathBuf,

    /// KO definition file
    #[arg(short='d', long, value_name="KO_DEFINITIONS", help="A TSV file with the KEGG module name in column 1 and its definition in column 2.")]
    pub ko_definitions: PathBuf,

    /// Output file
    #[arg(short='o', long, value_name="OUTPUT_FILE", help="A list with the KEGG module name whose definition is satisfied by the KEGG module.")]
    pub output: PathBuf,

}

