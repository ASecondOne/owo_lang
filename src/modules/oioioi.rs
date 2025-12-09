use crate::ast::{Expr, VarType};
use crate::interpreter::{Interpreter, RuntimeError, RuntimeResult, Value};
use std::collections::HashMap;

pub fn eval_oioioi_method(
    interp: &mut Interpreter,
    method: &str,
    args: Vec<Expr>,
) -> RuntimeResult<Value> {
    match method {
        "bookworm" => {
            if args.len() != 2 {
                return Err(RuntimeError("BookWorm() needs path and delimiter".into()));
            }
            let path_val = interp.eval_expr(args[0].clone())?;
            let path_str = Interpreter::to_path_string(path_val)?;
            let delim_val = interp.eval_expr(args[1].clone())?;
            let delim_raw = match delim_val {
                Value::Str(s) => s,
                other => {
                    return Err(RuntimeError(format!(
                        "BookWorm() delimiter must be LOTSOFCHARS, got {}",
                        other.type_name()
                    )));
                }
            };
            let delim = match delim_raw.as_str() {
                "\\n" => "\n".to_string(),
                "\\r\\n" => "\r\n".to_string(),
                "\\r" => "\r".to_string(),
                "\\t" => "\t".to_string(),
                _ => delim_raw,
            };

            let content = std::fs::read_to_string(path_str.clone())
                .map_err(|e| RuntimeError(format!("BookWorm() failed: {}", e)))?;
            let parts = if delim.is_empty() {
                vec![content]
            } else {
                content.split(&delim).map(|s| s.to_string()).collect()
            };
            let mut elements = HashMap::new();
            for (i, s) in parts.into_iter().enumerate() {
                elements.insert(i as i64, Value::Str(s));
            }
            Ok(Value::Array {
                elements,
                elem_type: Some(VarType::String),
            })
        }
        "bookwriter" => {
            if args.len() != 2 && args.len() != 3 {
                return Err(RuntimeError(
                    "BookWriter() needs path, text, and optional line index".into(),
                ));
            }
            let path_val = interp.eval_expr(args[0].clone())?;
            let path_str = Interpreter::to_path_string(path_val)?;
            let text_val = interp.eval_expr(args[1].clone())?;
            let text = match text_val {
                Value::Str(s) => s,
                other => {
                    return Err(RuntimeError(format!(
                        "BookWriter() text must be LOTSOFCHARS, got {}",
                        other.type_name()
                    )));
                }
            };

            if args.len() == 2 {
                std::fs::write(path_str, text)
                    .map_err(|e| RuntimeError(format!("BookWriter() failed: {}", e)))?;
                return Ok(Value::Null);
            }

            let idx_val = interp.eval_expr(args[2].clone())?;
            let idx_num = Interpreter::to_number(&idx_val)?;
            let idx = match idx_num {
                crate::interpreter::Number::Int(i) => i,
                crate::interpreter::Number::Float(f) => f as i64,
            };
            if idx < 0 {
                return Err(RuntimeError("BookWriter() line index must be >= 0".into()));
            }

            let existing = std::fs::read_to_string(&path_str).unwrap_or_else(|_| "".to_string());
            let mut lines: Vec<String> = existing.split('\n').map(|s| s.to_string()).collect();
            if lines.is_empty() {
                lines.push(String::new());
            }
            if idx as usize >= lines.len() {
                lines.resize(idx as usize + 1, String::new());
            }
            lines[idx as usize] = text;
            let out = lines.join("\n");
            std::fs::write(&path_str, out)
                .map_err(|e| RuntimeError(format!("BookWriter() failed: {}", e)))?;
            Ok(Value::Null)
        }
        _ => Err(RuntimeError(format!("Unknown OIOIOI method `{}`", method))),
    }
}
