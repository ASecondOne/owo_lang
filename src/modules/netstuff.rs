use crate::ast::{Expr, VarType};
use crate::interpreter::{Interpreter, RuntimeError, RuntimeResult, Value};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

pub fn eval_netstuff_method(
    interp: &mut Interpreter,
    method: &str,
    args: Vec<Expr>,
) -> RuntimeResult<Value> {
    match method {
        "ping" => {
            if args.len() < 1 || args.len() > 2 {
                return Err(RuntimeError("Ping() needs host and optional port".into()));
            }
            let host_val = interp.eval_expr(args[0].clone())?;
            let host = match host_val {
                Value::Str(s) => s,
                other => {
                    return Err(RuntimeError(format!(
                        "Ping() host must be LOTSOFCHARS, got {}",
                        other.type_name()
                    )));
                }
            };
            let port = if args.len() == 2 {
                let port_val = interp.eval_expr(args[1].clone())?;
                let port_num = Interpreter::to_number(&port_val)?;
                match port_num {
                    crate::interpreter::Number::Int(i) => i as u16,
                    crate::interpreter::Number::Float(f) => f as u16,
                }
            } else {
                80
            };

            let target = format!("{}:{}", host, port);
            let res = TcpStream::connect_timeout(
                &target
                    .to_socket_addrs()
                    .map_err(|e| RuntimeError(format!("Ping() resolve failed: {}", e)))?
                    .next()
                    .ok_or_else(|| RuntimeError("Ping() no addresses found".into()))?,
                Duration::from_millis(500),
            )
            .is_ok();
            Ok(Value::Bool(res))
        }

        "resolve" => {
            if args.len() != 1 {
                return Err(RuntimeError("Resolve() needs host".into()));
            }
            let host_val = interp.eval_expr(args[0].clone())?;
            let host = match host_val {
                Value::Str(s) => s,
                other => {
                    return Err(RuntimeError(format!(
                        "Resolve() host must be LOTSOFCHARS, got {}",
                        other.type_name()
                    )));
                }
            };
            let mut elements = std::collections::HashMap::new();
            for (i, addr) in (host.as_str(), 0u16)
                .to_socket_addrs()
                .map_err(|e| RuntimeError(format!("Resolve() failed: {}", e)))?
                .enumerate()
            {
                elements.insert(i as i64, Value::Str(addr.ip().to_string()));
            }
            Ok(Value::Array {
                elements,
                elem_type: Some(VarType::String),
            })
        }

        _ => Err(RuntimeError(format!(
            "Unknown NetStuff method `{}`",
            method
        ))),
    }
}
