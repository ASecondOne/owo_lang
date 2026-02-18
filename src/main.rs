mod ast;
mod interpreter;
mod lexer;
mod modules;
mod parser;
mod token;

use interpreter::Interpreter;
use lexer::Lexer;
use parser::Parser;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind, set_hook, take_hook};

fn main() {
    if let Some(script) = env::args().nth(1) {
        let raw = match fs::read_to_string(&script) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("Failed to read script: {}", script);
                return;
            }
        };
        let source = strip_header(&raw);
        let program = match compile_program(&source, &script) {
            Ok(p) => p,
            Err(err) => {
                eprintln!("Parse error: {}", err);
                return;
            }
        };
        let mut registry = HashMap::new();
        for reg in &program.register_decls {
            let funcs: Vec<_> = program
                .functions
                .iter()
                .filter(|f| reg.funcs.contains(&f.name))
                .cloned()
                .collect();
            registry.insert(reg.name.clone(), funcs);
        }
        run_program(program, registry);
    } else {
        let folder = "owo";
        let mut run_programs: Vec<(i32, ast::Program)> = Vec::new();
        let mut registry: HashMap<String, Vec<ast::FunctionDecl>> = HashMap::new();
        if let Ok(dir) = fs::read_dir(folder) {
            for entry in dir.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) != Some("owo") {
                    continue;
                }
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Some((run, order, body)) = parse_header(&raw) {
                        let label = path.to_string_lossy().into_owned();
                        let program = match compile_program(&body, &label) {
                            Ok(p) => p,
                            Err(err) => {
                                eprintln!("Parse error: {}", err);
                                return;
                            }
                        };
                        if run {
                            run_programs.push((order, program));
                        } else {
                            for reg in &program.register_decls {
                                let funcs: Vec<_> = program
                                    .functions
                                    .iter()
                                    .filter(|f| reg.funcs.contains(&f.name))
                                    .cloned()
                                    .collect();
                                registry.insert(reg.name.clone(), funcs);
                            }
                        }
                    }
                }
            }
        }
        if run_programs.is_empty() {
            eprintln!("No scripts opted in via SOURCE.SCRIPT.EXECUTION(\"YES\")[n]");
            return;
        }
        run_programs.sort_by_key(|(ord, _)| *ord);
        let merged_program = merge_programs(run_programs.into_iter().map(|(_, p)| p).collect());
        run_program(merged_program, registry);
    }
}

fn compile_program(source: &str, label: &str) -> Result<ast::Program, String> {
    let old_hook = take_hook();
    set_hook(Box::new(|_| {}));
    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        parser.parse()
    }));
    set_hook(old_hook);

    result.map_err(|panic_payload| format!("{}: {}", label, panic_message(panic_payload)))
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(msg) = payload.downcast_ref::<&str>() {
        return (*msg).to_string();
    }
    if let Some(msg) = payload.downcast_ref::<String>() {
        return msg.clone();
    }
    "unknown parser/lexer failure".to_string()
}

fn parse_header(raw: &str) -> Option<(bool, i32, String)> {
    let mut lines = raw.lines();
    let first = lines.next()?.trim();
    if !first.starts_with("SOURCE.SCRIPT.EXECUTION(") {
        return None;
    }
    let after_open = first.split_once('(')?.1;
    let (yesno_part, rest) = after_open.split_once(')')?;
    let run = yesno_part
        .trim()
        .trim_matches('"')
        .eq_ignore_ascii_case("YES");
    let order_part = rest.split_once('[')?.1;
    let order_str = order_part
        .trim_end_matches(']')
        .trim_end_matches("MASTER")
        .trim();
    let order = order_str.parse::<i32>().ok()?;
    let body: String = lines.collect::<Vec<_>>().join("\n");
    Some((run, order, body))
}

fn strip_header(raw: &str) -> String {
    let mut lines = raw.lines();
    if let Some(first) = lines.next() {
        if first.trim().starts_with("SOURCE.SCRIPT.EXECUTION(") {
            return lines.collect::<Vec<_>>().join("\n");
        }
    }
    raw.to_string()
}

fn merge_programs(programs: Vec<ast::Program>) -> ast::Program {
    let mut functions = Vec::new();
    let mut structs = Vec::new();
    let mut register_loads = Vec::new();
    for p in programs {
        functions.extend(p.functions);
        structs.extend(p.structs);
        register_loads.extend(p.register_loads);
    }
    ast::Program {
        functions,
        structs,
        register_decls: Vec::new(),
        register_loads,
    }
}

fn run_program(program: ast::Program, registry: HashMap<String, Vec<ast::FunctionDecl>>) {
    let mut vm = Interpreter::new().with_registry(registry);
    for reg in &program.register_loads {
        let _ = vm.load_registry(reg);
    }
    if let Err(err) = vm.run(program) {
        eprintln!("Runtime error: {}", err.0);
    }
}
