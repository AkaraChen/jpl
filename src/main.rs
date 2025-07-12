use inkwell::context::Context;
use std::fs;

mod ast;
mod compiler;
mod engine;
mod parser;
mod runtime;

fn main() {
    let source = fs::read_to_string("examples/function.jpl.json").expect("Failed to read file");
    let parser = parser::Parser::new();
    let ast = parser.parse(&source).expect("Failed to parse source");

    let context = Context::create();
    let compiler = compiler::Compiler::new(&context);
    let module = compiler.compile(&ast);

    engine::run(module);
}
