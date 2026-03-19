use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::builder::Builder;
use inkwell::values::{FunctionValue, IntValue, PointerValue};
use inkwell::targets::{InitializationConfig, Target, TargetMachine, RelocMode, CodeModel, FileType};
use inkwell::OptimizationLevel;
use std::path::Path;
use crate::ir::IrNode;

pub struct Compiler<'ctx> {
    pub context: &'ctx Context,
    pub module: Module<'ctx>,
    pub builder: Builder<'ctx>,
    pub sys_compute_meter: PointerValue<'ctx>,
    pub simd_width: u32,
}

impl<'ctx> Compiler<'ctx> {
    pub fn new(context: &'ctx Context, module_name: &str, simd_width: u32) -> Self {
        let module = context.create_module(module_name);
        let builder = context.create_builder();
        let i64_type = context.i64_type();
        let compute_global = module.add_global(i64_type, None, "sys_compute_meter");
        compute_global.set_initializer(&i64_type.const_int(100_000, false)); 
        Self { context, module, builder, sys_compute_meter: compute_global.as_pointer_value(), simd_width }
    }

    pub fn create_main_function(&self, name: &str) -> FunctionValue<'ctx> {
        let i64_type = self.context.i64_type();
        let fn_type = i64_type.fn_type(&[], false);
        let function = self.module.add_function(name, fn_type, None);
        let basic_block = self.context.append_basic_block(function, "entry");
        self.builder.position_at_end(basic_block);
        function
    }

    pub fn compile_ir(&self, ir: &IrNode) -> Result<IntValue<'ctx>, String> {
        match ir {
            IrNode::IntLiteral(n) => Ok(self.context.i64_type().const_int(*n as u64, false)),
            IrNode::Add(l, r) => {
                let lhs = self.compile_ir(l)?;
                let rhs = self.compile_ir(r)?;
                Ok(self.builder.build_int_add(lhs, rhs, "add").unwrap())
            }
            _ => Err("Native compilation requires further IR lowering.".into()),
        }
    }

    pub fn compile_and_return(&self, ir: &IrNode) -> Result<(), String> {
        let ret_val = self.compile_ir(ir)?;
        self.builder.build_return(Some(&ret_val)).unwrap();
        Ok(())
    }

    pub fn write_to_file(&self, filename: &str, _opt_level: u8) {
        Target::initialize_native(&InitializationConfig::default()).unwrap();
        let triple = TargetMachine::get_default_triple();
        let target = Target::from_triple(&triple).unwrap();
        let features = if self.simd_width >= 512 { "+avx512f" } else if self.simd_width >= 256 { "+avx2" } else { "" };
        let machine = target.create_target_machine(&triple, "generic", features, OptimizationLevel::Aggressive, RelocMode::Default, CodeModel::Default).unwrap();
        machine.write_to_file(&self.module, FileType::Object, Path::new(filename)).unwrap();
    }

    fn inject_gas_metering(&self) {
        let cur = self.builder.build_load(self.context.i64_type(), self.sys_compute_meter, "gas").unwrap().into_int_value();
        let dec = self.builder.build_int_sub(cur, self.context.i64_type().const_int(1, false), "dec").unwrap();
        self.builder.build_store(self.sys_compute_meter, dec).unwrap();
    }
}