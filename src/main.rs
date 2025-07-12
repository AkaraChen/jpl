use clap::{Parser, Subcommand};
use compiler::Compiler;
use inkwell::context::Context;
use parser::Parser as JplParser;
use std::fs;
use std::path::PathBuf;

mod ast;
mod compiler;
mod engine;
mod parser;
mod runtime;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compiles and runs a JPL file
    Run { path: PathBuf },
    /// Compiles a JPL file and prints the LLVM IR
    Compile { path: PathBuf },
}

fn main() {
    let cli = Cli::parse();

    let (path, is_compile) = match &cli.command {
        Commands::Run { path } => (path, false),
        Commands::Compile { path } => (path, true),
    };

    let source = fs::read_to_string(path).expect("Failed to read file");
    let ast = JplParser::new().parse(&source).expect("Failed to parse source");

    let context = Context::create();
    let compiler = Compiler::new(&context);
    let module = compiler.compile(&ast);

    if is_compile {
        // Print the LLVM IR to stdout
        module.print_to_file("/dev/stdout").unwrap();
    } else {
        engine::run(module);
    }
}
