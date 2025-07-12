use serde::Deserialize;

pub type Program = Vec<TopLevel>;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase", tag = "Type")]
pub enum TopLevel {
    Function(Function),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Function {
    pub name: String,
    pub parameters: Vec<Expression>,
    pub return_type: String,
    pub body: Vec<Expression>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase", tag = "Type")]
pub enum Expression {
    FunctionCall(FunctionCall),
    String(StringLiteral),
    Number(NumberLiteral),

    Identifier(Identifier),
    Let(LetStatement),
    Binary(BinaryExpression),
    If(IfExpression),
    Assignment(AssignmentExpression),
    For(ForExpression),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct FunctionCall {
    pub name: String,
    pub arguments: Vec<Expression>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct StringLiteral {
    pub value: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Identifier {
    pub name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LetStatement {
    pub name: Identifier,
    pub value: Box<Expression>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct NumberLiteral {
    pub value: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BinaryExpression {
    pub operator: Operator,
    pub left: Box<Expression>,
    pub right: Box<Expression>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum Operator {
    Add,
    Subtract,
    Multiply,
    Divide,
    GreaterThan,
    LessThan,
    Equal,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct IfExpression {
    pub condition: Box<Expression>,
    pub consequence: Vec<Expression>,
    pub alternative: Option<Vec<Expression>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AssignmentExpression {
    pub name: Identifier,
    pub value: Box<Expression>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ForExpression {
    pub initializer: Box<Expression>,
    pub condition: Box<Expression>,
    pub post: Box<Expression>,
    pub body: Vec<Expression>,
}
