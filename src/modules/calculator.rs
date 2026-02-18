use crate::ast::Expr;
use crate::interpreter::{Interpreter, Number, RuntimeError, RuntimeResult, Value};

pub fn eval_calculator_method(
    interp: &mut Interpreter,
    method: &str,
    args: Vec<Expr>,
) -> RuntimeResult<Value> {
    let need_two = |name: &str, count: usize| {
        if count != 2 {
            Err(RuntimeError(format!("{}() needs 2 arguments", name)))
        } else {
            Ok(())
        }
    };

    match method {
        "add" | "sub" | "mul" | "div" | "power" | "mod" => {
            need_two(method, args.len())?;
            let a = interp.eval_expr(args[0].clone())?;
            let b = interp.eval_expr(args[1].clone())?;
            let a_num = Interpreter::to_number(&a)?;
            let b_num = Interpreter::to_number(&b)?;
            let is_float = matches!(a_num, Number::Float(_)) || matches!(b_num, Number::Float(_));

            let res = match method {
                "add" => match (a_num, b_num) {
                    (Number::Float(x), Number::Float(y)) => Value::Float(x + y),
                    (Number::Float(x), Number::Int(y)) => Value::Float(x + y as f64),
                    (Number::Int(x), Number::Float(y)) => Value::Float(x as f64 + y),
                    (Number::Int(x), Number::Int(y)) => Value::Int(x + y),
                },
                "sub" => match (a_num, b_num) {
                    (Number::Float(x), Number::Float(y)) => Value::Float(x - y),
                    (Number::Float(x), Number::Int(y)) => Value::Float(x - y as f64),
                    (Number::Int(x), Number::Float(y)) => Value::Float(x as f64 - y),
                    (Number::Int(x), Number::Int(y)) => Value::Int(x - y),
                },
                "mul" => match (a_num, b_num) {
                    (Number::Float(x), Number::Float(y)) => Value::Float(x * y),
                    (Number::Float(x), Number::Int(y)) => Value::Float(x * y as f64),
                    (Number::Int(x), Number::Float(y)) => Value::Float(x as f64 * y),
                    (Number::Int(x), Number::Int(y)) => Value::Int(x * y),
                },
                "div" => {
                    let denom_zero = match b_num {
                        Number::Float(f) => f == 0.0,
                        Number::Int(i) => i == 0,
                    };
                    if denom_zero {
                        return Err(RuntimeError("Division by zero".into()));
                    }
                    match (a_num, b_num) {
                        (Number::Float(x), Number::Float(y)) => Value::Float(x / y),
                        (Number::Float(x), Number::Int(y)) => Value::Float(x / y as f64),
                        (Number::Int(x), Number::Float(y)) => Value::Float(x as f64 / y),
                        (Number::Int(x), Number::Int(y)) => Value::Int(x / y),
                    }
                }
                "power" => match (a_num, b_num) {
                    (Number::Float(x), Number::Float(y)) => Value::Float(x.powf(y)),
                    (Number::Float(x), Number::Int(y)) => Value::Float(x.powf(y as f64)),
                    (Number::Int(x), Number::Float(y)) => Value::Float((x as f64).powf(y)),
                    (Number::Int(x), Number::Int(y)) => {
                        Value::Int(x.pow(y.try_into().unwrap_or(0)))
                    }
                },
                "mod" => match (a_num, b_num) {
                    (Number::Float(_), Number::Float(y)) if y == 0.0 => {
                        return Err(RuntimeError("Modulo by zero".into()));
                    }
                    (Number::Float(_), Number::Int(y)) if y == 0 => {
                        return Err(RuntimeError("Modulo by zero".into()));
                    }
                    (Number::Int(_), Number::Float(y)) if y == 0.0 => {
                        return Err(RuntimeError("Modulo by zero".into()));
                    }
                    (Number::Int(_), Number::Int(y)) if y == 0 => {
                        return Err(RuntimeError("Modulo by zero".into()));
                    }
                    (Number::Float(x), Number::Float(y)) => Value::Float(x % y),
                    (Number::Float(x), Number::Int(y)) => Value::Float(x % y as f64),
                    (Number::Int(x), Number::Float(y)) => Value::Float(x as f64 % y),
                    (Number::Int(x), Number::Int(y)) => Value::Int(x % y),
                },
                _ => unreachable!(),
            };

            if let Value::Float(f) = res {
                if !is_float && f.fract() == 0.0 {
                    return Ok(Value::Int(f as i64));
                }
            }
            Ok(res)
        }

        _ => Err(RuntimeError(format!(
            "Unknown calculator method `{}`",
            method
        ))),
    }
}
