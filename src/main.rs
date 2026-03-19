use std::fs;
use std::collections::HashMap;
use clap::Parser as ClapParser;
use inkwell::context::Context;

mod ast;
mod parser;
mod typecheck;
mod ir;
mod vm;
mod codegen;
mod abi;

#[derive(ClapParser, Debug)]
#[command(author, version, about = "Autarky Compiler", long_about = None)]
struct Args {
    #[arg(short, long)]
    file: String,
    #[arg(long, default_value_t = false)]
    compile: bool,
    #[arg(long, default_value_t = false)]
    enforce_tco: bool,
    #[arg(long, default_value_t = 0)]
    simd_width: u32,
    #[arg(short = 'O', long, default_value_t = 3)]
    opt: u8,
    #[arg(long)]
    payload: Option<String>,
}

fn main() {
    let args = Args::parse();
    let source = fs::read_to_string(&args.file).expect("Failed to read file");
    let mut parser = crate::parser::Parser::new(&source);
    let mut ast = parser.parse().expect("Parsing failed");

    if let Some(hex_payload) = &args.payload {
        let payload_expr = abi::deserialize_hex(hex_payload).expect("Failed to parse ABI payload");
        ast = ast::Expr::App {
            func: Box::new(ast),
            arg: Box::new(payload_expr),
            tail_position: false,
        };
    }

    let checker = crate::typecheck::TypeChecker::new(args.enforce_tco);
    let mut env = HashMap::new();
    
    // TYPECHECKER SEEDING: Ensure intrinsics are known at compile time
    env.insert("SYS_COMPUTE".to_string(), crate::ast::Type::Int);
    env.insert("SYS_CREDITS".to_string(), crate::ast::Type::Int);

    checker.check(env, &mut ast, false).expect("Optimized Type Check Failed");

    let ir_root = crate::ir::erase_proofs(&ast);

    if args.compile {
        let context = Context::create();
        let compiler = crate::codegen::Compiler::new(&context, "atk_kernel", args.simd_width);
        compiler.create_main_function("main");
        if let Err(e) = compiler.compile_and_return(&ir_root) {
            eprintln!("❌ LLVM Compilation Failed: {}", e);
            std::process::exit(1);
        }
        let out_file = args.file.replace(".aut", ".o");
        compiler.write_to_file(&out_file, args.opt);
        println!("✅ Optimized Object file generated: {}", out_file);
    } else {
        let mut machine = crate::vm::VirtualMachine::new();
        
        // VM SEEDING: Provide actual runtime values (crate::vm::Value)
        let mut vm_env = HashMap::new();
        vm_env.insert("SYS_COMPUTE".to_string(), crate::vm::Value::Int(1_000_000));
        vm_env.insert("SYS_CREDITS".to_string(), crate::vm::Value::Int(1_000));

        let vm_res = machine.evaluate(&vm_env, &ir_root).expect("VM Execution Failed");
        println!("✅ VM Result: {:?}", vm_res);
    }
}