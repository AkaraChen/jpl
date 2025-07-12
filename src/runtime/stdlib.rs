use inkwell::context::Context;
use inkwell::module::Module;

pub fn declare_println<'ctx>(module: &Module<'ctx>, context: &'ctx Context) {
    let ptr_type = context.ptr_type(inkwell::AddressSpace::default());
    let puts_type = context.i32_type().fn_type(&[ptr_type.into()], false);
    module.add_function("puts", puts_type, None);
}

pub fn declare_print_int<'ctx>(module: &Module<'ctx>, context: &'ctx Context) {
    // Declare the C printf function
    let ptr_type = context.ptr_type(inkwell::AddressSpace::default());
    let printf_type = context.i32_type().fn_type(&[ptr_type.into()], true);
    let printf_func = module.add_function("printf", printf_type, None);

    // Create our print_int wrapper function
    let i64_type = context.i64_type();
    let print_int_type = context.void_type().fn_type(&[i64_type.into()], false);
    let print_int_func = module.add_function("print_int", print_int_type, None);

    // Implement the wrapper function
    let basic_block = context.append_basic_block(print_int_func, "entry");
    let builder = context.create_builder();
    builder.position_at_end(basic_block);

    // Create format string as a global constant
    let format_str = builder.build_global_string_ptr("%d\n", ".str").unwrap();
    let value = print_int_func.get_first_param().unwrap().into_int_value();

    // Call printf
    builder
        .build_call(
            printf_func,
            &[format_str.as_pointer_value().into(), value.into()],
            "printf_call",
        )
        .unwrap();
    builder.build_return(None).unwrap();
}
