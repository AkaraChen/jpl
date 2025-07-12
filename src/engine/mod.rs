use inkwell::module::Module;
use inkwell::OptimizationLevel;

pub fn run(module: Module) {
    let engine = module
        .create_jit_execution_engine(OptimizationLevel::None)
        .unwrap();

    type MainFunc = unsafe extern "C" fn();

    let main_fn = unsafe { engine.get_function::<MainFunc>("main").unwrap() };

    unsafe {
        main_fn.call();
    }
}
