use crate::ast::Program;

pub struct Parser;

impl Parser {
    pub fn new() -> Self {
        Parser
    }

    pub fn parse(&self, source: &str) -> Result<Program, serde_json::Error> {
        serde_json::from_str(source)
    }
}
