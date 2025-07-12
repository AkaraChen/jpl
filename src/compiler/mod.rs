use crate::ast::{Expression, Function, Operator, Program, TopLevel};
use crate::runtime;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::values::{FunctionValue, PointerValue};
use std::collections::HashMap;

struct Environment<'ctx> {
    parent: Option<Box<Environment<'ctx>>>,
    values: HashMap<String, (PointerValue<'ctx>, inkwell::types::BasicTypeEnum<'ctx>)>,
}

impl<'ctx> Environment<'ctx> {
    fn new(parent: Option<Box<Environment<'ctx>>>) -> Self {
        Environment {
            parent,
            values: HashMap::new(),
        }
    }

    fn get(&self, name: &str) -> Option<(PointerValue<'ctx>, inkwell::types::BasicTypeEnum<'ctx>)> {
        if let Some(value) = self.values.get(name) {
            return Some(*value);
        }

        if let Some(parent) = &self.parent {
            return parent.get(name);
        }

        None
    }

    fn define(
        &mut self,
        name: &str,
        pointer: PointerValue<'ctx>,
        ty: inkwell::types::BasicTypeEnum<'ctx>,
    ) {
        self.values.insert(name.to_string(), (pointer, ty));
    }
}

pub struct Compiler<'ctx> {
    context: &'ctx Context,
    builder: Builder<'ctx>,
    alloca_builder: Builder<'ctx>,
    module: Module<'ctx>,
    functions: HashMap<String, FunctionValue<'ctx>>,
    environment: Option<Box<Environment<'ctx>>>,
}

impl<'ctx> Compiler<'ctx> {
    fn compile_function(&mut self, func: &Function) {
        let function_name = &func.name;
        // For now, all params are i64. This will need to be updated for type support.
        let param_types: Vec<_> = func.parameters.iter().map(|_| self.context.i64_type().into()).collect();
        let fn_type = self.context.void_type().fn_type(&param_types, false);
        let function = self.module.add_function(function_name, fn_type, None);
        self.functions.insert(function_name.clone(), function);

        let entry = self.context.append_basic_block(function, "entry");
        self.builder.position_at_end(entry);

        let parent_env = self.environment.take();
        self.environment = Some(Box::new(Environment::new(parent_env)));

        for (i, param) in function.get_param_iter().enumerate() {
            if let Expression::Identifier(id) = &func.parameters[i] {
                let alloca = self.builder.build_alloca(self.context.i64_type(), &id.name).unwrap();
                self.builder.build_store(alloca, param).unwrap();
                self.environment.as_mut().unwrap().define(&id.name, alloca, self.context.i64_type().into());
            }
        }

        for expr in &func.body {
            self.compile_expression(expr);
        }

        let _ = self.builder.build_return(None);
        self.environment = self.environment.take().unwrap().parent;
    }

    pub fn new(context: &'ctx Context) -> Self {
        let builder = context.create_builder();
        let alloca_builder = context.create_builder();
        let module = context.create_module("jpl");
        let mut functions = HashMap::new();

        // Load standard library
        runtime::stdlib::declare_println(&module, context);
        let println_func = module.get_function("puts").unwrap();
        functions.insert("println".to_string(), println_func);

        runtime::stdlib::declare_print_int(&module, context);
        let print_int_func = module.get_function("print_int").unwrap();
        functions.insert("print_int".to_string(), print_int_func);

        Compiler {
            context,
            builder,
            alloca_builder,
            module,
            functions,
            environment: Some(Box::new(Environment::new(None))),
        }
    }

    pub fn compile(mut self, ast: &Program) -> Module<'ctx> {
        for top_level in ast {
            match top_level {
                TopLevel::Function(f) => self.compile_function(f),
            }
        }

        self.module
    }

    fn compile_expression(
        &mut self,
        expr: &Expression,
    ) -> Option<inkwell::values::BasicValueEnum<'ctx>> {
        match expr {
            Expression::Let(let_stmt) => {
                let value = self.compile_expression(&let_stmt.value).unwrap();
                let ty = value.get_type();
                let pointer = self
                    .alloca_builder
                    .build_alloca(ty, &let_stmt.name.name)
                    .unwrap();
                self.builder.build_store(pointer, value).unwrap();

                self.environment
                    .as_mut()
                    .unwrap()
                    .define(&let_stmt.name.name, pointer, ty);
                None
            }
            Expression::Identifier(id) => {
                let (pointer, ty) = self.environment.as_ref().unwrap().get(&id.name).unwrap();
                Some(self.builder.build_load(ty, pointer, &id.name).unwrap())
            }
            Expression::String(s) => {
                let ptr = self
                    .builder
                    .build_global_string_ptr(&s.value, ".str")
                    .unwrap();
                Some(ptr.as_pointer_value().into())
            }
            Expression::FunctionCall(call) => {
                if call.name == "println" {
                    let puts_func = self.module.get_function("puts").unwrap();
                    for arg in &call.arguments {
                        let value = self.compile_expression(arg).unwrap();
                        self.builder.build_call(puts_func, &[value.into()], "call").unwrap();
                    }
                    None
                } else {
                    let func = self.module.get_function(&call.name).expect("Function not found");

                    let mut args = Vec::new();
                    for arg_expr in &call.arguments {
                        args.push(self.compile_expression(arg_expr).unwrap().into());
                    }

                    self.builder.build_call(func, &args, "call").unwrap();
                    None
                }
            }
            Expression::Number(n) => Some(
                self.context
                    .i64_type()
                    .const_int(n.value as u64, false)
                    .into(),
            ),
            Expression::Binary(expr) => {
                let left = self
                    .compile_expression(&expr.left)
                    .unwrap()
                    .into_int_value();
                let right = self
                    .compile_expression(&expr.right)
                    .unwrap()
                    .into_int_value();

                let result = match expr.operator {
                    Operator::Add => self
                        .builder
                        .build_int_add(left, right, "add")
                        .unwrap()
                        .into(),
                    Operator::Subtract => self
                        .builder
                        .build_int_sub(left, right, "sub")
                        .unwrap()
                        .into(),
                    Operator::Multiply => self
                        .builder
                        .build_int_mul(left, right, "mul")
                        .unwrap()
                        .into(),
                    Operator::Divide => self
                        .builder
                        .build_int_signed_div(left, right, "div")
                        .unwrap()
                        .into(),
                    Operator::Equal | Operator::GreaterThan | Operator::LessThan => {
                        let op = match expr.operator {
                            Operator::Equal => inkwell::IntPredicate::EQ,
                            Operator::GreaterThan => inkwell::IntPredicate::SGT,
                            Operator::LessThan => inkwell::IntPredicate::SLT,
                            _ => unreachable!(),
                        };
                        self.builder
                            .build_int_compare(op, left, right, "cmp")
                            .unwrap()
                            .into()
                    }
                };

                Some(result)
            }
            Expression::If(if_expr) => {
                let condition = self
                    .compile_expression(&if_expr.condition)
                    .unwrap()
                    .into_int_value();

                let parent_function = self
                    .builder
                    .get_insert_block()
                    .unwrap()
                    .get_parent()
                    .unwrap();

                let then_block = self.context.append_basic_block(parent_function, "then");
                let else_block = self.context.append_basic_block(parent_function, "else");
                let merge_block = self.context.append_basic_block(parent_function, "merge");

                self.builder
                    .build_conditional_branch(condition, then_block, else_block)
                    .unwrap();

                // Build Then Block
                self.builder.position_at_end(then_block);
                let then_value = self.compile_expression(if_expr.consequence.last().unwrap());
                self.builder
                    .build_unconditional_branch(merge_block)
                    .unwrap();
                let then_block = self.builder.get_insert_block().unwrap();

                // Build Else Block
                self.builder.position_at_end(else_block);
                let else_value = if let Some(alternative) = &if_expr.alternative {
                    self.compile_expression(alternative.last().unwrap())
                } else {
                    None
                };
                self.builder
                    .build_unconditional_branch(merge_block)
                    .unwrap();
                let else_block = self.builder.get_insert_block().unwrap();

                // Position builder at the end of the merge block
                self.builder.position_at_end(merge_block);

                let phi = self
                    .builder
                    .build_phi(self.context.i64_type(), "iftmp")
                    .unwrap();
                if let Some(then_value) = then_value {
                    phi.add_incoming(&[(&then_value, then_block)]);
                }
                if let Some(else_value) = else_value {
                    phi.add_incoming(&[(&else_value, else_block)]);
                }

                Some(phi.as_basic_value())
            }
            Expression::Assignment(expr) => {
                let new_value = self.compile_expression(&expr.value).unwrap();
                let (pointer, _ty) = self
                    .environment
                    .as_ref()
                    .unwrap()
                    .get(&expr.name.name)
                    .unwrap();
                self.builder.build_store(pointer, new_value).unwrap();
                None
            }
            Expression::For(expr) => {
                let parent_function = self
                    .builder
                    .get_insert_block()
                    .unwrap()
                    .get_parent()
                    .unwrap();

                let parent_env = self.environment.take();
                self.environment = Some(Box::new(Environment::new(parent_env)));

                // Initializer runs once before the loop starts.
                self.compile_expression(&expr.initializer);

                let loop_cond_block = self
                    .context
                    .append_basic_block(parent_function, "loop_cond");
                let loop_body_block = self
                    .context
                    .append_basic_block(parent_function, "loop_body");
                let loop_post_block = self
                    .context
                    .append_basic_block(parent_function, "loop_post");
                let after_loop_block = self
                    .context
                    .append_basic_block(parent_function, "after_loop");

                self.builder
                    .build_unconditional_branch(loop_cond_block)
                    .unwrap();

                // Loop Condition Block
                self.builder.position_at_end(loop_cond_block);
                let cond = self
                    .compile_expression(&expr.condition)
                    .unwrap()
                    .into_int_value();
                self.builder
                    .build_conditional_branch(cond, loop_body_block, after_loop_block)
                    .unwrap();

                // Loop Body Block
                self.builder.position_at_end(loop_body_block);
                for body_expr in &expr.body {
                    self.compile_expression(body_expr);
                }
                self.builder
                    .build_unconditional_branch(loop_post_block)
                    .unwrap();

                // Loop Post Block
                self.builder.position_at_end(loop_post_block);
                self.compile_expression(&expr.post);
                self.builder
                    .build_unconditional_branch(loop_cond_block)
                    .unwrap();

                // After Loop Block
                self.builder.position_at_end(after_loop_block);

                self.environment = self.environment.take().unwrap().parent;

                let phi = self
                    .builder
                    .build_phi(self.context.i64_type(), "for_loop_phi")
                    .unwrap();
                // For now, for loops will evaluate to 0. We can change this later.
                phi.add_incoming(&[(
                    &self.context.i64_type().const_int(0, false),
                    after_loop_block,
                )]);

                Some(phi.as_basic_value())
            }
        }
    }
}
