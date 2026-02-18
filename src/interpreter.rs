use crate::ast::{
    CatchClause, ExecType, Expr, FunctionDecl, Program, ReturnType, Statement, VarType, Visibility,
};
use crate::modules::{calculator, netstuff, oioioi};
use std::{collections::HashMap, env, path::PathBuf, sync::mpsc, time::Duration};

#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Byte(u8),
    Str(String),
    SourceKey(String),
    Bool(bool),
    Path(String),
    SimChain(bool),
    Connection {
        target: String,
        started: bool,
        finished: bool,
        killed: bool,
        result: Option<Box<Value>>,
    },
    Array {
        elements: HashMap<i64, Value>,
        elem_type: Option<VarType>,
    },
    Bubble {
        elements: Vec<Value>,
        elem_type: Option<VarType>,
    },
    AwaitPending,
    Struct {
        name: String,
        fields: HashMap<String, Value>,
        privates: std::collections::HashSet<String>,
        methods: HashMap<String, (FunctionDecl, bool)>,
    },
    Null,
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Byte(a), Value::Byte(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::SourceKey(a), Value::SourceKey(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::SimChain(a), Value::SimChain(b)) => a == b,
            (
                Value::Connection {
                    target: ta,
                    started: sa,
                    finished: fa,
                    killed: ka,
                    ..
                },
                Value::Connection {
                    target: tb,
                    started: sb,
                    finished: fb,
                    killed: kb,
                    ..
                },
            ) => ta == tb && sa == sb && fa == fb && ka == kb,
            (
                Value::Array {
                    elements: ea,
                    elem_type: ta,
                },
                Value::Array {
                    elements: eb,
                    elem_type: tb,
                },
            ) => ta == tb && ea == eb,
            (
                Value::Bubble {
                    elements: ea,
                    elem_type: ta,
                },
                Value::Bubble {
                    elements: eb,
                    elem_type: tb,
                },
            ) => ta == tb && ea == eb,
            (Value::AwaitPending, Value::AwaitPending) => true,
            (
                Value::Struct {
                    name: na,
                    fields: fa,
                    ..
                },
                Value::Struct {
                    name: nb,
                    fields: fb,
                    ..
                },
            ) => na == nb && fa == fb,
            (Value::Null, Value::Null) => true,
            _ => false,
        }
    }
}

impl Value {
    pub(crate) fn type_name(&self) -> &'static str {
        match self {
            Value::Int(_) => "NUMNUM",
            Value::Float(_) => "FLOWTING",
            Value::Byte(_) => "SMOL",
            Value::Str(_) => "LOTSOFCHARS",
            Value::SourceKey(_) => "SOURCEKEY",
            Value::Bool(_) => "BOOL",
            Value::Path(_) => "PATH",
            Value::SimChain(_) => "SIMCHAIN",
            Value::Connection { .. } => "Connection",
            Value::Array { .. } => "ARRAY",
            Value::Bubble { .. } => "BUBBLE",
            Value::AwaitPending => "AWAITPENDING",
            Value::Struct { .. } => "STRUCT",
            Value::Null => "NULL",
        }
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Int(v) => write!(f, "{v}"),
            Value::Float(v) => write!(f, "{v}"),
            Value::Byte(v) => write!(f, "{v}"),
            Value::Str(v) => write!(f, "{v}"),
            Value::SourceKey(v) => write!(f, "{v}"),
            Value::Bool(v) => write!(f, "{v}"),
            Value::Path(p) => write!(f, "{p}"),
            Value::SimChain(b) => write!(f, "simchain({})", b),
            Value::Connection {
                target,
                started,
                finished,
                killed,
                ..
            } => write!(
                f,
                "Connection(target={}, started={}, finished={}, killed={})",
                target, started, finished, killed
            ),
            Value::Array { elements, .. } => write!(f, "[len={}]", elements.len()),
            Value::Bubble { elements, .. } => write!(f, "(bubble size={})", elements.len()),
            Value::AwaitPending => write!(f, "awaitPending"),
            Value::Struct { fields, .. } => write!(f, "{{len={}}}", fields.len()),
            Value::Null => write!(f, "0"),
        }
    }
}

#[derive(Debug)]
pub struct RuntimeError(pub String);

pub(crate) type RuntimeResult<T> = Result<T, RuntimeError>;

#[derive(Debug, Clone)]
enum ExecSignal {
    Return(Value),
    Break,
    Continue,
}

pub struct Interpreter {
    globals: HashMap<String, Value>,
    locals: Vec<HashMap<String, Value>>,
    functions: HashMap<String, FunctionDecl>,
    registry: HashMap<String, Vec<FunctionDecl>>,
    modules_global: std::collections::HashSet<String>,
    modules_local: Vec<std::collections::HashSet<String>>,
    master_stack: Vec<bool>,
    structs: HashMap<String, Value>,
    struct_templates: HashMap<String, Value>,
    current_struct: Vec<String>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            globals: HashMap::new(),
            locals: Vec::new(),
            functions: HashMap::new(),
            registry: HashMap::new(),
            modules_global: std::collections::HashSet::new(),
            modules_local: Vec::new(),
            master_stack: Vec::new(),
            structs: HashMap::new(),
            struct_templates: HashMap::new(),
            current_struct: Vec::new(),
        }
    }

    pub fn with_registry(mut self, reg: HashMap<String, Vec<FunctionDecl>>) -> Self {
        self.registry = reg;
        self
    }

    pub fn run(&mut self, program: Program) -> RuntimeResult<()> {
        self.functions = program
            .functions
            .iter()
            .map(|f| (f.name.clone(), f.clone()))
            .collect();

        for s in program.structs {
            let mut fields = HashMap::new();
            let mut privates = std::collections::HashSet::new();
            for field in s.fields {
                let val = self.eval(field.value)?;
                let coerced = Self::coerce_to_declared(
                    &format!("{}::{}", s.name, field.name),
                    val,
                    field.var_type,
                )?;
                if !field.is_pub {
                    privates.insert(field.name.clone());
                }
                fields.insert(field.name, coerced);
            }

            let mut methods = HashMap::new();
            for m in s.methods {
                let is_pub = matches!(m.visibility, Visibility::Pub);
                methods.insert(m.name.to_lowercase(), (m, is_pub));
            }

            let template = Value::Struct {
                name: s.name.clone(),
                fields: fields.clone(),
                privates: privates.clone(),
                methods: methods.clone(),
            };

            self.struct_templates
                .insert(s.name.clone(), template.clone());
            self.structs.insert(s.name.clone(), template);
        }

        let master_count = program.functions.iter().filter(|f| f.master).count();

        if master_count == 0 {
            return Err(RuntimeError(
                "At least one MASTER function is required".into(),
            ));
        }

        if master_count > 1 {
            return Err(RuntimeError(
                "Multiple MASTER functions defined; only one allowed".into(),
            ));
        }

        for f in program.functions.iter().filter(|f| f.master) {
            let swallow = matches!(f.exec_type, ExecType::Midnight);
            self.execute_function(f, swallow)?;
        }

        for f in program
            .functions
            .iter()
            .filter(|f| matches!(f.exec_type, ExecType::Day) && !f.master)
        {
            let swallow = matches!(f.exec_type, ExecType::Midnight);
            self.execute_function(f, swallow)?;
        }

        for f in program
            .functions
            .iter()
            .filter(|f| matches!(f.exec_type, ExecType::Midday) && !f.master)
        {
            let swallow = matches!(f.exec_type, ExecType::Midnight);
            self.execute_function(f, swallow)?;
        }

        Ok(())
    }

    fn execute_function(
        &mut self,
        func: &FunctionDecl,
        swallow_errors: bool,
    ) -> RuntimeResult<Value> {
        self.locals.push(HashMap::new());
        self.modules_local.push(std::collections::HashSet::new());
        self.master_stack.push(func.master);

        let result = self.execute_block(func.body.clone());

        self.master_stack.pop();
        self.modules_local.pop();
        self.locals.pop();

        match result {
            Ok(Some(ExecSignal::Return(val))) => {
                self.enforce_return_type(func, val).or_else(|err| {
                    if swallow_errors {
                        Ok(Value::Null)
                    } else {
                        Err(err)
                    }
                })
            }
            Ok(Some(ExecSignal::Break)) | Ok(Some(ExecSignal::Continue)) => {
                Err(RuntimeError("break/continue outside of loop".into()))
            }
            Ok(None) => {
                let default = Value::Null;
                self.enforce_return_type(func, default.clone())
                    .or_else(|err| {
                        if swallow_errors {
                            Ok(Value::Null)
                        } else {
                            Err(err)
                        }
                    })
            }
            Err(e) => {
                if swallow_errors {
                    Ok(Value::Null)
                } else {
                    Err(e)
                }
            }
        }
    }

    fn enforce_return_type(&self, func: &FunctionDecl, value: Value) -> RuntimeResult<Value> {
        use ReturnType::*;

        let ok = match func.return_type {
            Int => matches!(value, Value::Int(_)),
            String => matches!(value, Value::Str(_)),
            Float => matches!(value, Value::Float(_)),
            Byte => matches!(value, Value::Byte(_)),
            Bool => matches!(value, Value::Bool(_)),
            Null => matches!(value, Value::Null),
            Custom(ref s) => match &value {
                Value::Struct { name, .. } if name == s => true,
                Value::Bubble { .. } if s == "BUBBLE" => true,
                _ => false,
            },
            ReturnType::Bubble => matches!(value, Value::Bubble { .. }),
        };

        if ok {
            Ok(value)
        } else {
            Err(RuntimeError(format!(
                "Function `{}` must return {:?}, got {}",
                func.name,
                func.return_type,
                value.type_name()
            )))
        }
    }

    fn invoke_function(&mut self, name: &str, swallow_errors: bool) -> RuntimeResult<Value> {
        let func = self
            .functions
            .get(name)
            .cloned()
            .ok_or_else(|| RuntimeError(format!("Unknown function `{}`", name)))?;

        let swallow = swallow_errors || matches!(func.exec_type, ExecType::Midnight);
        self.execute_function(&func, swallow)
    }

    fn get_var(&self, name: &str) -> Option<Value> {
        for scope in self.locals.iter().rev() {
            if let Some(v) = scope.get(name) {
                return Some(v.clone());
            }
        }
        if let Some(v) = self.globals.get(name) {
            return Some(v.clone());
        }
        self.structs.get(name).cloned()
    }

    pub fn load_registry(&mut self, key: &str) -> RuntimeResult<()> {
        let funcs = self
            .registry
            .get(key)
            .cloned()
            .ok_or_else(|| RuntimeError(format!("No registry named `{}`", key)))?;
        for f in funcs {
            self.functions.insert(f.name.clone(), f);
        }
        Ok(())
    }

    fn module_available(&self, name: &str) -> bool {
        for scope in self.modules_local.iter().rev() {
            if scope.contains(name) {
                return true;
            }
        }
        self.modules_global.contains(name)
    }

    pub(crate) fn to_path_string(val: Value) -> RuntimeResult<String> {
        match val {
            Value::Path(p) => Ok(p),
            Value::Str(s) => Ok(s),
            other => Err(RuntimeError(format!(
                "Expected PATH or LOTSOFCHARS, got {}",
                other.type_name()
            ))),
        }
    }

    fn set_var(&mut self, name: &str, value: Value) {
        for scope in self.locals.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), value);
                return;
            }
        }
        self.globals.insert(name.to_string(), value);
    }

    fn set_existing_var(&mut self, name: &str, value: Value) -> RuntimeResult<()> {
        for scope in self.locals.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), value);
                return Ok(());
            }
        }
        if self.globals.contains_key(name) {
            self.globals.insert(name.to_string(), value);
            return Ok(());
        }
        Err(RuntimeError(format!(
            "Cannot assign to unknown variable `{}`",
            name
        )))
    }

    fn commit_state_from(&mut self, other: Interpreter) {
        self.globals = other.globals;
        self.locals = other.locals;
        self.functions = other.functions;
        self.registry = other.registry;
        self.modules_global = other.modules_global;
        self.modules_local = other.modules_local;
        self.master_stack = other.master_stack;
        self.structs = other.structs;
        self.struct_templates = other.struct_templates;
        self.current_struct = other.current_struct;
    }

    fn vartype_of(value: &Value) -> VarType {
        match value {
            Value::Int(_) => VarType::Int,
            Value::Float(_) => VarType::Float,
            Value::Byte(_) => VarType::Byte,
            Value::Str(_) => VarType::String,
            Value::SourceKey(_) => VarType::String,
            Value::Bool(_) => VarType::Bool,
            Value::Path(_) => VarType::Custom("PATH".into()),
            Value::Array { .. } => VarType::Custom("ARARARY".into()),
            Value::Bubble { .. } => VarType::Bubble,
            Value::AwaitPending => VarType::Custom("AWAITPENDING".into()),
            Value::Struct { name, .. } => VarType::Custom(name.clone()),
            Value::SimChain(_) => VarType::Custom("SIMCHAIN".into()),
            Value::Connection { .. } => VarType::Custom("Connection".into()),
            Value::Null => VarType::Null,
        }
    }

    fn execute_block(&mut self, block: Vec<Statement>) -> RuntimeResult<Option<ExecSignal>> {
        for stmt in block {
            if let Some(sig) = self.execute(stmt)? {
                return Ok(Some(sig));
            }
        }
        Ok(None)
    }

    fn execute(&mut self, stmt: Statement) -> RuntimeResult<Option<ExecSignal>> {
        match stmt {
            Statement::Print(expr) => {
                let value = self.eval(expr)?;
                println!("{value}");
                Ok(None)
            }

            Statement::ExprStmt(expr) => {
                if let Expr::FunctionCall(name) = &expr {
                    if name == "SOURCE.REGISTER.LOAD" {
                        return Err(RuntimeError(
                            "call SOURCE.REGISTER.LOAD(\"name\") to load a registry".into(),
                        ));
                    }
                }
                let _ = self.eval(expr)?;
                Ok(None)
            }

            Statement::VarDecl {
                name,
                var_type,
                value,
                lonely,
            } => {
                let v = self.eval(value)?;
                let stored = Self::coerce_to_declared(&name, v, var_type)?;
                if lonely {
                    if let Some(scope) = self.locals.last_mut() {
                        scope.insert(name, stored);
                    } else {
                        self.globals.insert(name, stored);
                    }
                } else {
                    self.globals.insert(name, stored);
                }
                Ok(None)
            }

            Statement::Assign { name, value } => {
                let v = self.eval(value)?;
                self.set_existing_var(&name, v)?;
                Ok(None)
            }

            Statement::Import(module) => {
                let m = module.to_lowercase();
                if *self.master_stack.last().unwrap_or(&false) {
                    self.modules_global.insert(m);
                } else if let Some(scope) = self.modules_local.last_mut() {
                    scope.insert(m);
                }
                Ok(None)
            }

            Statement::If {
                condition,
                body,
                else_branch,
            } => {
                let cond_val = self.eval(condition)?;
                let cond_bool = match cond_val {
                    Value::Bool(b) => b,
                    other => {
                        return Err(RuntimeError(format!(
                            "IfThis expected BOOL, found {}",
                            other.type_name()
                        )));
                    }
                };

                if cond_bool {
                    for s in body {
                        if let Some(sig) = self.execute(s)? {
                            return Ok(Some(sig));
                        }
                    }
                } else if let Some(branch) = else_branch {
                    if let Some(sig) = self.execute(*branch)? {
                        return Ok(Some(sig));
                    }
                }
                Ok(None)
            }

            Statement::Else(body) => {
                for s in body {
                    if let Some(sig) = self.execute(s)? {
                        return Ok(Some(sig));
                    }
                }
                Ok(None)
            }

            Statement::While { condition, body } => {
                let cond_expr = condition;

                while {
                    let cond_val = self.eval(cond_expr.clone())?;
                    match cond_val {
                        Value::Bool(b) => b,
                        other => {
                            return Err(RuntimeError(format!(
                                "loop condition must be BOOL, found {}",
                                other.type_name()
                            )));
                        }
                    }
                } {
                    for s in body.clone() {
                        if let Some(sig) = self.execute(s)? {
                            match sig {
                                ExecSignal::Return(_) => return Ok(Some(sig)),
                                ExecSignal::Break => return Ok(None),
                                ExecSignal::Continue => break,
                            }
                        }
                    }
                }
                Ok(None)
            }

            Statement::TryCatch {
                try_block,
                handlers,
            } => {
                let mut tmp = Interpreter {
                    globals: self.globals.clone(),
                    locals: self.locals.clone(),
                    functions: self.functions.clone(),
                    registry: self.registry.clone(),
                    modules_global: self.modules_global.clone(),
                    modules_local: self.modules_local.clone(),
                    master_stack: self.master_stack.clone(),
                    structs: self.structs.clone(),
                    struct_templates: self.struct_templates.clone(),
                    current_struct: self.current_struct.clone(),
                };

                let try_result = tmp.execute_block(try_block);

                match try_result {
                    Ok(Some(sig)) => {
                        self.commit_state_from(tmp);
                        Ok(Some(sig))
                    }
                    Ok(None) => {
                        self.commit_state_from(tmp);
                        Ok(None)
                    }
                    Err(orig_err) => {
                        for CatchClause { condition, body } in handlers {
                            let cond_ok = match condition {
                                None => true,
                                Some(expr) => {
                                    let val = self.eval(expr)?;
                                    match val {
                                        Value::Bool(b) => b,
                                        other => {
                                            return Err(RuntimeError(format!(
                                                "findOut condition must be BOOL, found {}",
                                                other.type_name()
                                            )));
                                        }
                                    }
                                }
                            };

                            if cond_ok {
                                for s in body {
                                    if let Some(sig) = self.execute(s)? {
                                        return Ok(Some(sig));
                                    }
                                }
                                return Ok(None);
                            }
                        }
                        Err(orig_err)
                    }
                }
            }

            Statement::Return(expr_opt) => {
                let val = match expr_opt {
                    Some(e) => self.eval(e)?,
                    None => Value::Null,
                };
                Ok(Some(ExecSignal::Return(val)))
            }
            Statement::Break => Ok(Some(ExecSignal::Break)),
            Statement::Continue => Ok(Some(ExecSignal::Continue)),

            Statement::AssignIndex { name, index, value } => {
                let mut scope_idx: Option<usize> = None;
                for i in (0..self.locals.len()).rev() {
                    if self.locals[i].contains_key(&name) {
                        scope_idx = Some(i);
                        break;
                    }
                }

                let mut arr_val = if let Some(i) = scope_idx {
                    match self.locals[i].get(&name) {
                        Some(Value::Array {
                            elements,
                            elem_type,
                        }) => Value::Array {
                            elements: elements.clone(),
                            elem_type: elem_type.clone(),
                        },
                        Some(other) => {
                            return Err(RuntimeError(format!(
                                "`{}` is not an ARRAY (is {})",
                                name,
                                other.type_name()
                            )));
                        }
                        None => unreachable!(),
                    }
                } else if let Some(Value::Array {
                    elements,
                    elem_type,
                }) = self.globals.get(&name)
                {
                    Value::Array {
                        elements: elements.clone(),
                        elem_type: elem_type.clone(),
                    }
                } else if let Some(other) = self.globals.get(&name) {
                    return Err(RuntimeError(format!(
                        "`{}` is not an ARRAY (is {})",
                        name,
                        other.type_name()
                    )));
                } else {
                    return Err(RuntimeError(format!("Unknown array `{}`", name)));
                };

                let idx_val = self.eval(index)?;
                let idx_num = Self::to_number(&idx_val)?;
                let idx_i64 = match idx_num {
                    Number::Int(i) => i,
                    Number::Float(f) => f as i64,
                };

                let val_to_store = self.eval(value)?;

                if let Value::Array {
                    elements,
                    elem_type,
                } = &mut arr_val
                {
                    let enforced = match elem_type {
                        Some(t) => Self::coerce_to_declared(
                            &format!("{}[]", name),
                            val_to_store,
                            t.clone(),
                        )?,
                        None => val_to_store,
                    };
                    elements.insert(idx_i64, enforced);
                }

                if let Some(i) = scope_idx {
                    if let Some(scope) = self.locals.get_mut(i) {
                        scope.insert(name, arr_val);
                    }
                } else {
                    self.globals.insert(name, arr_val);
                }
                Ok(None)
            }

            Statement::ForEach {
                name,
                var_type,
                array,
                body,
            } => {
                let arr_val = self.eval(array)?;
                let elements = match arr_val {
                    Value::Array { elements, .. } => elements,
                    other => {
                        return Err(RuntimeError(format!(
                            "ForEvery expects ARRAY, got {}",
                            other.type_name()
                        )));
                    }
                };
                let mut keys: Vec<i64> = elements.keys().copied().collect();
                keys.sort_unstable();

                for k in keys {
                    let val = elements.get(&k).cloned().unwrap_or(Value::Null);
                    let coerced = Self::coerce_to_declared(&name, val, var_type.clone())?;
                    self.locals.push(HashMap::new());
                    self.locals
                        .last_mut()
                        .unwrap()
                        .insert(name.clone(), coerced);
                    for s in body.clone() {
                        if let Some(sig) = self.execute(s)? {
                            match sig {
                                ExecSignal::Return(_) => {
                                    self.locals.pop();
                                    return Ok(Some(sig));
                                }
                                ExecSignal::Break => {
                                    self.locals.pop();
                                    return Ok(None);
                                }
                                ExecSignal::Continue => break,
                            }
                        }
                    }
                    self.locals.pop();
                }

                Ok(None)
            }

            Statement::Switch {
                target,
                branches,
                default,
            } => {
                let target_val = self.eval(target)?;
                for (case_expr, case_body) in branches {
                    let case_val = self.eval(case_expr)?;
                    if Self::values_equal(&target_val, &case_val)? {
                        for s in case_body {
                            if let Some(sig) = self.execute(s)? {
                                return Ok(Some(sig));
                            }
                        }
                        return Ok(None);
                    }
                }

                if let Some(def_body) = default {
                    for s in def_body {
                        if let Some(sig) = self.execute(s)? {
                            return Ok(Some(sig));
                        }
                    }
                }
                Ok(None)
            }

            Statement::For {
                init,
                condition,
                increment,
                body,
            } => {
                if let Some(init_stmt) = init {
                    self.execute(*init_stmt)?;
                }

                loop {
                    if let Some(cond_expr) = &condition {
                        let cond_val = self.eval(cond_expr.clone())?;
                        match cond_val {
                            Value::Bool(b) => {
                                if !b {
                                    break;
                                }
                            }
                            other => {
                                return Err(RuntimeError(format!(
                                    "forgor condition must be BOOL, found {}",
                                    other.type_name()
                                )));
                            }
                        }
                    }

                    for s in body.clone() {
                        if let Some(sig) = self.execute(s)? {
                            match sig {
                                ExecSignal::Return(_) => return Ok(Some(sig)),
                                ExecSignal::Break => return Ok(None),
                                ExecSignal::Continue => break,
                            }
                        }
                    }

                    if let Some(inc_stmt) = &increment {
                        self.execute((**inc_stmt).clone())?;
                    }
                }

                Ok(None)
            }
        }
    }

    fn coerce_to_declared(name: &str, value: Value, var_type: VarType) -> RuntimeResult<Value> {
        if let Value::Array {
            elements,
            elem_type: _,
        } = value
        {
            return Ok(Value::Array {
                elements,
                elem_type: Some(var_type),
            });
        }
        if let Value::Bubble {
            elements,
            elem_type: _,
        } = value
        {
            return Ok(Value::Bubble {
                elements,
                elem_type: None,
            });
        }

        match var_type {
            VarType::Int => Self::into_int(value, name),
            VarType::Float => Self::into_float(value, name),
            VarType::Byte => Self::into_byte(value, name),
            VarType::String => Self::into_string(value, name),
            VarType::Bool => Self::into_bool(value, name),
            VarType::Null => Ok(Value::Null),
            VarType::Custom(s) => Self::into_struct(value, name, &s),
            VarType::Bubble => match value {
                Value::Bubble { elements, .. } => Ok(Value::Bubble {
                    elements,
                    elem_type: None,
                }),
                Value::Array { elements, .. } => Ok(Value::Bubble {
                    elements: elements.into_iter().map(|(_, v)| v).collect(),
                    elem_type: None,
                }),
                other => Err(RuntimeError(format!(
                    "Variable `{}` expects BUBBLE, got {}",
                    name,
                    other.type_name()
                ))),
            },
        }
    }

    fn into_int(value: Value, name: &str) -> RuntimeResult<Value> {
        match value {
            Value::Int(v) => Ok(Value::Int(v)),
            Value::Byte(v) => Ok(Value::Int(v as i64)),
            Value::Float(f) if f.fract() == 0.0 => Ok(Value::Int(f as i64)),
            Value::Null => Ok(Value::Int(0)),
            Value::Array { .. } => Err(RuntimeError(format!(
                "Variable `{}` expects NUMNUM, got ARRAY",
                name
            ))),
            other => Err(RuntimeError(format!(
                "Variable `{}` expects NUMNUM, got {}",
                name,
                other.type_name()
            ))),
        }
    }

    fn into_float(value: Value, name: &str) -> RuntimeResult<Value> {
        match value {
            Value::Float(f) => Ok(Value::Float(f)),
            Value::Int(i) => Ok(Value::Float(i as f64)),
            Value::Byte(b) => Ok(Value::Float(b as f64)),
            Value::Null => Ok(Value::Float(0.0)),
            other => Err(RuntimeError(format!(
                "Variable `{}` expects FLOWTING, got {}",
                name,
                other.type_name()
            ))),
        }
    }

    fn into_byte(value: Value, name: &str) -> RuntimeResult<Value> {
        match value {
            Value::Byte(b) => Ok(Value::Byte(b)),
            Value::Int(i) if (0..=255).contains(&i) => Ok(Value::Byte(i as u8)),
            Value::Float(f) if f.fract() == 0.0 && (0.0..=255.0).contains(&f) => {
                Ok(Value::Byte(f as u8))
            }
            Value::Null => Ok(Value::Byte(0)),
            Value::Array { .. } => Err(RuntimeError(format!(
                "Variable `{}` expects SMOL (0-255), got ARRAY",
                name
            ))),
            other => Err(RuntimeError(format!(
                "Variable `{}` expects SMOL (0-255), got {}",
                name,
                other.type_name()
            ))),
        }
    }

    fn into_string(value: Value, name: &str) -> RuntimeResult<Value> {
        match value {
            Value::Str(s) => Ok(Value::Str(s)),
            Value::Array { .. } => Err(RuntimeError(format!(
                "Variable `{}` expects LOTSOFCHARS, got ARRAY",
                name
            ))),
            Value::Path(_) => Err(RuntimeError(format!(
                "Variable `{}` expects LOTSOFCHARS, got PATH",
                name
            ))),
            other => Err(RuntimeError(format!(
                "Variable `{}` expects LOTSOFCHARS, got {}",
                name,
                other.type_name()
            ))),
        }
    }

    fn into_bool(value: Value, name: &str) -> RuntimeResult<Value> {
        match value {
            Value::Bool(b) => Ok(Value::Bool(b)),
            Value::Array { .. } => Err(RuntimeError(format!(
                "Variable `{}` expects BOOL, got ARRAY",
                name
            ))),
            Value::Path(_) => Err(RuntimeError(format!(
                "Variable `{}` expects BOOL, got PATH",
                name
            ))),
            other => Err(RuntimeError(format!(
                "Variable `{}` expects BOOL, got {}",
                name,
                other.type_name()
            ))),
        }
    }

    fn into_struct(value: Value, name: &str, expected: &str) -> RuntimeResult<Value> {
        match value {
            Value::Struct { name: ref s, .. } if s == expected => Ok(value),
            Value::Path(p) if expected == "PATH" => Ok(Value::Path(p)),
            Value::Str(s) if expected == "PATH" => Ok(Value::Path(s)),
            Value::Connection { .. } if expected == "Connection" => Ok(value),
            other => Err(RuntimeError(format!(
                "Variable `{}` expects struct `{}`, got {}",
                name,
                expected,
                other.type_name()
            ))),
        }
    }

    pub(crate) fn eval_expr(&mut self, expr: Expr) -> RuntimeResult<Value> {
        self.eval(expr)
    }

    fn eval(&mut self, expr: Expr) -> RuntimeResult<Value> {
        match expr {
            Expr::Number(n) => Ok(Value::Int(n)),

            Expr::FloatLiteral(f) => Ok(Value::Float(f)),

            Expr::StringLiteral(s) => Ok(Value::Str(s)),

            Expr::BoolLiteral(b) => Ok(Value::Bool(b)),

            Expr::StructLiteral { name, args } => {
                if name == "PATH" {
                    if args.len() != 1 {
                        return Err(RuntimeError(
                            "PATH expects one argument like ASS[PATH](\"/some/path\")".into(),
                        ));
                    }
                    let path_val = self.eval(args[0].clone())?;
                    let path_str = Self::to_path_string(path_val)?;
                    return Ok(Value::Path(path_str));
                }

                if name == "Connection" {
                    if args.len() != 1 {
                        return Err(RuntimeError(
                            "Connection expects one argument like ASS[Connection](someFunc)".into(),
                        ));
                    }
                    let func_val = self.eval(args[0].clone())?;
                    let func_name = match func_val {
                        Value::Str(s) => s,
                        Value::Int(i) => i.to_string(),
                        Value::Float(f) => f.to_string(),
                        Value::Byte(b) => (b as i64).to_string(),
                        other => {
                            return Err(RuntimeError(format!(
                                "Connection target must be LOTSOFCHARS/number, got {}",
                                other.type_name()
                            )));
                        }
                    };
                    return Ok(Value::Connection {
                        target: func_name,
                        started: false,
                        finished: false,
                        killed: false,
                        result: None,
                    });
                }

                if name == "BUBBLE" {
                    if !args.is_empty() {
                        return Err(RuntimeError(
                            "BUBBLE does not take arguments: use ASS[BUBBLE]".into(),
                        ));
                    }
                    return Ok(Value::Bubble {
                        elements: Vec::new(),
                        elem_type: None,
                    });
                }

                let template = self
                    .struct_templates
                    .get(&name)
                    .cloned()
                    .ok_or_else(|| RuntimeError(format!("Unknown struct `{}`", name)))?;

                if !args.is_empty() {
                    return Err(RuntimeError(
                        "Struct constructors do not take arguments (except PATH)".into(),
                    ));
                }
                Ok(template)
            }

            Expr::FunctionCall(name) => {
                if name == "SOURCE.REGISTER.LOAD" {
                    return Err(RuntimeError(
                        "SOURCE.REGISTER.LOAD requires argument, use call SOURCE.REGISTER.LOAD with one string"
                            .into(),
                    ));
                }
                let swallow_errors = if let Some(func) = self.functions.get(&name) {
                    matches!(func.exec_type, ExecType::Midnight)
                } else {
                    false
                };
                self.invoke_function(&name, swallow_errors)
            }

            Expr::Identifier(name) => self
                .get_var(&name)
                .ok_or_else(|| RuntimeError(format!("Unknown variable `{}`", name))),

            Expr::RegisterLoad(name) => {
                self.load_registry(&name)?;
                Ok(Value::Null)
            }

            Expr::BinaryOp { left, op, right } => {
                let left_val = self.eval(*left)?;
                let right_val = self.eval(*right)?;
                self.apply_binary_op(left_val, op.as_str(), right_val)
            }

            Expr::Swallow { expr, fallback } => match self.eval(*expr) {
                Ok(v) => Ok(v),
                Err(_) => self.eval(*fallback),
            },

            Expr::MergeConflict { left, right, mode } => {
                let left_val = self.eval(*left)?;
                let right_val = self.eval(*right)?;

                let left_str = match left_val {
                    Value::Str(s) => s,
                    other => {
                        return Err(RuntimeError(format!(
                            "mergeConflict expects LOTSOFCHARS, left is {}",
                            other.type_name()
                        )));
                    }
                };

                let right_str = match right_val {
                    Value::Str(s) => s,
                    other => {
                        return Err(RuntimeError(format!(
                            "mergeConflict expects LOTSOFCHARS, right is {}",
                            other.type_name()
                        )));
                    }
                };

                let has_conflict = Self::strings_conflict(&left_str, &right_str);

                if !has_conflict {
                    return Ok(Value::Str(left_str));
                }

                let mode_expr = mode.ok_or_else(|| {
                    RuntimeError("mergeConflict had conflict but no merge() provided".into())
                })?;

                let mode_val = self.eval(*mode_expr)?;
                let mode_str = match mode_val {
                    Value::Str(s) => s,
                    other => {
                        return Err(RuntimeError(format!(
                            "merge() mode must be LOTSOFCHARS, got {}",
                            other.type_name()
                        )));
                    }
                };

                if mode_str.is_empty() {
                    return Err(RuntimeError(
                        "merge() mode cannot be empty when conflict occurs".into(),
                    ));
                }

                let merged = Self::merge_strings(&left_str, &right_str, &mode_str)?;
                Ok(Value::Str(merged))
            }

            Expr::ArrayLiteral => Ok(Value::Array {
                elements: HashMap::new(),
                elem_type: None,
            }),

            Expr::Index { target, index } => {
                if let Expr::Identifier(ref n) = *target {
                    if n == "SOURCE" {
                        let key_val = self.eval(*index)?;
                        let key = match key_val {
                            Value::Str(s) => s,
                            other => {
                                return Err(RuntimeError(format!(
                                    "SOURCE[...] expects LOTSOFCHARS key, got {}",
                                    other.type_name()
                                )));
                            }
                        };
                        return Ok(Value::SourceKey(key));
                    }
                }
                let target_val = self.eval(*target)?;
                let idx_val = self.eval(*index)?;
                let idx_num = Self::to_number(&idx_val)?;
                let idx_i64 = match idx_num {
                    Number::Int(i) => i,
                    Number::Float(f) => f as i64,
                };

                match target_val {
                    Value::Array { elements, .. } => {
                        Ok(elements.get(&idx_i64).cloned().unwrap_or(Value::Null))
                    }
                    Value::Bubble { elements, .. } => {
                        let idx = idx_i64 as usize;
                        Ok(elements.get(idx).cloned().unwrap_or(Value::Null))
                    }
                    other => Err(RuntimeError(format!(
                        "Indexing requires ARRAY or BUBBLE, found {}",
                        other.type_name()
                    ))),
                }
            }

            Expr::Property { target, name } => {
                let target_val = self.eval(*target)?;
                if let Value::Struct {
                    name: sname,
                    fields,
                    privates,
                    ..
                } = target_val
                {
                    if privates.contains(&name)
                        && self
                            .current_struct
                            .last()
                            .map(|n| n != &sname)
                            .unwrap_or(true)
                    {
                        return Err(RuntimeError(format!("Field `{}` is notPub", name)));
                    }
                    return fields
                        .get(&name)
                        .cloned()
                        .ok_or_else(|| RuntimeError(format!("Unknown field `{}`", name)));
                }
                Err(RuntimeError(format!(
                    "Property access requires STRUCT, found {}",
                    target_val.type_name()
                )))
            }

            Expr::MethodCall { target, name, args } => {
                let name_lc = name.to_lowercase();

                if let Expr::Identifier(ref n) = *target {
                    let n_lc = n.to_lowercase();
                    if n_lc == "calculator" {
                        if !self.module_available("calculator") {
                            return Err(RuntimeError(
                                "calculator module not loaded; use GimmeThat calculator".into(),
                            ));
                        }
                        return calculator::eval_calculator_method(self, &name_lc, args);
                    } else if n_lc == "oioioi" {
                        if !self.module_available("oioioi") {
                            return Err(RuntimeError(
                                "oioioi module not loaded; use GimmeThat OIOIOI".into(),
                            ));
                        }
                        return oioioi::eval_oioioi_method(self, &name_lc, args);
                    } else if n_lc == "netstuff" {
                        if !self.module_available("netstuff") {
                            return Err(RuntimeError(
                                "netstuff module not loaded; use GimmeThat NetStuff".into(),
                            ));
                        }
                        return netstuff::eval_netstuff_method(self, &name_lc, args);
                    }
                }

                let (target_val, target_ident) = match *target {
                    Expr::Identifier(n) => {
                        let v = self
                            .get_var(&n)
                            .ok_or_else(|| RuntimeError(format!("Unknown variable `{}`", n)))?;
                        (v, Some(n))
                    }
                    other => (self.eval(other)?, None),
                };

                if let Value::Struct {
                    name: sname,
                    methods,
                    fields,
                    ..
                } = &target_val
                {
                    if let Some((func, is_pub)) = methods.get(&name_lc) {
                        if !args.is_empty() {
                            return Err(RuntimeError(
                                "Struct methods currently do not take arguments".into(),
                            ));
                        }
                        if !*is_pub
                            && self
                                .current_struct
                                .last()
                                .map(|n| n != sname)
                                .unwrap_or(true)
                        {
                            return Err(RuntimeError(format!("Method `{}` is notPub", name)));
                        }
                        self.current_struct.push(sname.clone());
                        self.locals.push(fields.clone());
                        let result = self.execute_function(func, false);
                        self.locals.pop();
                        self.current_struct.pop();
                        return result;
                    }
                }

                if let Value::SimChain(acc) = target_val {
                    return match name_lc.as_str() {
                        "ok" => Ok(Value::Bool(acc)),
                        _ => {
                            if args.len() != 1 {
                                return Err(RuntimeError(
                                    "simelaritys chain steps need 1 BOOL argument".into(),
                                ));
                            }
                            let cond_val = self.eval(args[0].clone())?;
                            let cond_bool = match cond_val {
                                Value::Bool(b) => b,
                                other => {
                                    return Err(RuntimeError(format!(
                                        "simelaritys chain expects BOOL, got {}",
                                        other.type_name()
                                    )));
                                }
                            };
                            Ok(Value::SimChain(acc && cond_bool))
                        }
                    };
                }

                if let Value::Connection {
                    target,
                    started,
                    finished,
                    killed,
                    result,
                } = target_val
                {
                    return match name_lc.as_str() {
                        "start" => {
                            if killed {
                                return Err(RuntimeError("Connection is killed".into()));
                            }
                            if started && !finished {
                                return Err(RuntimeError("Connection already started".into()));
                            }
                            let val = self.invoke_function(&target, false)?;
                            let new_conn = Value::Connection {
                                target,
                                started: true,
                                finished: true,
                                killed: false,
                                result: Some(Box::new(val)),
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, new_conn.clone());
                            }
                            Ok(new_conn)
                        }
                        "awayit" => {
                            if killed {
                                return Err(RuntimeError("Connection is killed".into()));
                            }
                            if started && finished {
                                return Ok(*result.unwrap_or_else(|| Box::new(Value::Null)));
                            }
                            let val = self.invoke_function(&target, false)?;
                            let new_conn = Value::Connection {
                                target: target.clone(),
                                started: true,
                                finished: true,
                                killed: false,
                                result: Some(Box::new(val.clone())),
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, new_conn);
                            }
                            Ok(val)
                        }
                        "wait" => {
                            if args.len() != 1 {
                                return Err(RuntimeError("wait() needs seconds".into()));
                            }
                            let secs_val = self.eval(args[0].clone())?;
                            let secs_num = Self::to_number(&secs_val)?;
                            let secs = match secs_num {
                                Number::Int(i) => i as f64,
                                Number::Float(f) => f,
                            };
                            if secs < 0.0 {
                                return Err(RuntimeError("wait() seconds must be >= 0".into()));
                            }
                            std::thread::sleep(Duration::from_secs_f64(secs));
                            Ok(Value::Connection {
                                target,
                                started,
                                finished,
                                killed,
                                result,
                            })
                        }
                        "kill" => {
                            let new_conn = Value::Connection {
                                target,
                                started,
                                finished,
                                killed: true,
                                result,
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, new_conn.clone());
                            }
                            Ok(new_conn)
                        }
                        _ => Err(RuntimeError(format!(
                            "Unknown Connection method `{}`",
                            name
                        ))),
                    };
                }

                match name_lc.as_str() {
                    "await?" => match target_val {
                        Value::SourceKey(_) | Value::Str(_) => {
                            if args.len() != 1 {
                                return Err(RuntimeError(
                                    "await?() needs 1 LOTSOFCHARS argument".into(),
                                ));
                            }
                            let mode_val = self.eval(args[0].clone())?;
                            let mode = match mode_val {
                                Value::Str(s) => s,
                                other => {
                                    return Err(RuntimeError(format!(
                                        "await?() expects LOTSOFCHARS, got {}",
                                        other.type_name()
                                    )));
                                }
                            };
                            if mode.eq_ignore_ascii_case("yes") {
                                use std::io::{self, Write};
                                print!("input> ");
                                let _ = io::stdout().flush();
                                let mut buf = String::new();
                                io::stdin()
                                    .read_line(&mut buf)
                                    .map_err(|e| RuntimeError(format!("await?() failed: {}", e)))?;
                                return Ok(Value::Str(
                                    buf.trim_end_matches(&['\r', '\n'][..]).to_string(),
                                ));
                            } else {
                                return Ok(Value::AwaitPending);
                            }
                        }
                        other => Err(RuntimeError(format!(
                            "await?() expects SOURCE[...] or LOTSOFCHARS, got {}",
                            other.type_name()
                        ))),
                    },
                    "timeout" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("TimeOut() needs exactly 1 argument".into()));
                        }
                        let secs_val = self.eval(args[0].clone())?;
                        let secs_num = Self::to_number(&secs_val)?;
                        let secs = match secs_num {
                            Number::Int(i) if i >= 0 => i as u64,
                            Number::Float(f) if f >= 0.0 => f as u64,
                            _ => {
                                return Err(RuntimeError(
                                    "TimeOut() expects non-negative number of seconds".into(),
                                ));
                            }
                        };

                        if let Value::AwaitPending = target_val {
                            use std::io::{self, Write};
                            let (tx, rx) = mpsc::channel();
                            std::thread::spawn(move || {
                                let mut buf = String::new();
                                print!("input> ");
                                let _ = io::stdout().flush();
                                let res = io::stdin().read_line(&mut buf).ok();
                                let _ = tx.send(res.map(|_| buf));
                            });
                            match rx.recv_timeout(Duration::from_secs(secs)) {
                                Ok(Some(buf)) => Ok(Value::Str(
                                    buf.trim_end_matches(&['\r', '\n'][..]).to_string(),
                                )),
                                Ok(None) => {
                                    Err(RuntimeError("await?() failed reading input".into()))
                                }
                                Err(mpsc::RecvTimeoutError::Timeout) => {
                                    Err(RuntimeError(format!("await?() timed out after {}s", secs)))
                                }
                                Err(e) => Err(RuntimeError(format!(
                                    "await?() error waiting for input: {}",
                                    e
                                ))),
                            }
                        } else {
                            Err(RuntimeError("TimeOut() must follow await?(\"No\")".into()))
                        }
                    }
                    "leg" => match target_val {
                        Value::Str(s) => Ok(Value::Int(s.chars().count() as i64)),
                        Value::Array { elements, .. } => Ok(Value::Int(elements.len() as i64)),
                        Value::Bubble { elements, .. } => Ok(Value::Int(elements.len() as i64)),
                        other => Err(RuntimeError(format!(
                            "leg() expects LOTSOFCHARS or ARRAY/BUBBLE, got {}",
                            other.type_name()
                        ))),
                    },

                    "replacio" => {
                        if args.len() != 2 {
                            return Err(RuntimeError("replacio() needs old and new text".into()));
                        }
                        let old_val = self.eval(args[0].clone())?;
                        let new_val = self.eval(args[1].clone())?;
                        let old = match old_val {
                            Value::Str(s) => s,
                            other => {
                                return Err(RuntimeError(format!(
                                    "replacio() old must be LOTSOFCHARS, got {}",
                                    other.type_name()
                                )));
                            }
                        };
                        let new_s = match new_val {
                            Value::Str(s) => s,
                            other => {
                                return Err(RuntimeError(format!(
                                    "replacio() new must be LOTSOFCHARS, got {}",
                                    other.type_name()
                                )));
                            }
                        };
                        match target_val {
                            Value::Str(s) => Ok(Value::Str(s.replace(&old, &new_s))),
                            other => Err(RuntimeError(format!(
                                "replacio() expects LOTSOFCHARS, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "splitzo" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("splitzo() needs one delimiter".into()));
                        }
                        let delim_val = self.eval(args[0].clone())?;
                        let delim = match delim_val {
                            Value::Str(s) => s,
                            other => {
                                return Err(RuntimeError(format!(
                                    "splitzo() delimiter must be LOTSOFCHARS, got {}",
                                    other.type_name()
                                )));
                            }
                        };
                        match target_val {
                            Value::Str(s) => {
                                let mut elements = HashMap::new();
                                for (i, part) in s.split(&delim).enumerate() {
                                    elements.insert(i as i64, Value::Str(part.to_string()));
                                }
                                Ok(Value::Array {
                                    elements,
                                    elem_type: Some(VarType::String),
                                })
                            }
                            other => Err(RuntimeError(format!(
                                "splitzo() expects LOTSOFCHARS, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "trimtrim" => match target_val {
                        Value::Str(s) => Ok(Value::Str(s.trim().to_string())),
                        other => Err(RuntimeError(format!(
                            "trimtrim() expects LOTSOFCHARS, got {}",
                            other.type_name()
                        ))),
                    },

                    "revvv" => match target_val {
                        Value::Str(s) => Ok(Value::Str(s.chars().rev().collect())),
                        other => Err(RuntimeError(format!(
                            "revvv() expects LOTSOFCHARS, got {}",
                            other.type_name()
                        ))),
                    },

                    "parmesan" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("parmesan() needs 1 type name".into()));
                        }
                        let type_val = self.eval(args[0].clone())?;
                        let type_str = match type_val {
                            Value::Str(s) => s.to_uppercase(),
                            other => {
                                return Err(RuntimeError(format!(
                                    "parmesan() expects LOTSOFCHARS type name, got {}",
                                    other.type_name()
                                )));
                            }
                        };
                        let s = match target_val {
                            Value::Str(st) => st,
                            other => {
                                return Err(RuntimeError(format!(
                                    "parmesan() target must be LOTSOFCHARS, got {}",
                                    other.type_name()
                                )));
                            }
                        };
                        match type_str.as_str() {
                            "NUMNUM" => s.parse::<i64>().map(Value::Int).map_err(|_| {
                                RuntimeError("parmesan() failed to parse NUMNUM".into())
                            }),
                            "FLOWTING" => s.parse::<f64>().map(Value::Float).map_err(|_| {
                                RuntimeError("parmesan() failed to parse FLOWTING".into())
                            }),
                            "SMOL" => s.parse::<u8>().map(Value::Byte).map_err(|_| {
                                RuntimeError("parmesan() failed to parse SMOL (0-255)".into())
                            }),
                            "BOOL" => {
                                let v = s.to_lowercase();
                                match v.as_str() {
                                    "true" => Ok(Value::Bool(true)),
                                    "false" => Ok(Value::Bool(false)),
                                    _ => Err(RuntimeError(
                                        "parmesan() failed to parse BOOL (true/false)".into(),
                                    )),
                                }
                            }
                            "LOTSOFCHARS" => Ok(Value::Str(s)),
                            _ => Err(RuntimeError(format!(
                                "parmesan() unknown type {}",
                                type_str
                            ))),
                        }
                    }

                    "tocharararararr" => match target_val {
                        Value::Str(s) => {
                            let mut elements = HashMap::new();
                            for (i, ch) in s.chars().enumerate() {
                                elements.insert(i as i64, Value::Str(ch.to_string()));
                            }
                            Ok(Value::Array {
                                elements,
                                elem_type: Some(VarType::String),
                            })
                        }
                        other => Err(RuntimeError(format!(
                            "ToCharARARARARR() expects LOTSOFCHARS, got {}",
                            other.type_name()
                        ))),
                    },

                    "wegoingup" => match target_val {
                        Value::Str(s) => Ok(Value::Str(s.to_uppercase())),
                        other => Err(RuntimeError(format!(
                            "WEGOINGUP() expects LOTSOFCHARS, got {}",
                            other.type_name()
                        ))),
                    },

                    "wegoingdown" => match target_val {
                        Value::Str(s) => Ok(Value::Str(s.to_lowercase())),
                        other => Err(RuntimeError(format!(
                            "WEGOINGDOWN() expects LOTSOFCHARS, got {}",
                            other.type_name()
                        ))),
                    },

                    "gatherstuff" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("GatherStuff() needs 1 argument".into()));
                        }
                        let key_val = self.eval(args[0].clone())?;
                        let key_num = Self::to_number(&key_val)?;
                        let key_i64 = match key_num {
                            Number::Int(i) => i,
                            Number::Float(f) => f as i64,
                        };

                        match target_val {
                            Value::Array { elements, .. } => {
                                elements.get(&key_i64).cloned().ok_or_else(|| {
                                    RuntimeError("GatherStuff() could not find that key".into())
                                })
                            }
                            Value::Bubble { elements, .. } => {
                                let idx = key_i64 as usize;
                                elements.get(idx).cloned().ok_or_else(|| {
                                    RuntimeError("GatherStuff() could not find that index".into())
                                })
                            }
                            other => Err(RuntimeError(format!(
                                "GatherStuff() expects ARRAY or BUBBLE, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "erazer" => match target_val {
                        Value::Array { elem_type, .. } => {
                            let cleared = Value::Array {
                                elements: HashMap::new(),
                                elem_type,
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, cleared.clone());
                            }
                            Ok(cleared)
                        }
                        Value::Bubble { elem_type, .. } => {
                            let cleared = Value::Bubble {
                                elements: Vec::new(),
                                elem_type,
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, cleared.clone());
                            }
                            Ok(cleared)
                        }
                        other => Err(RuntimeError(format!(
                            "Erazer() expects ARRAY or BUBBLE, got {}",
                            other.type_name()
                        ))),
                    },

                    "push" => match target_val {
                        Value::Array {
                            mut elements,
                            elem_type,
                        } => {
                            if args.len() != 2 {
                                return Err(RuntimeError("push() needs key and value".into()));
                            }
                            let key_val = self.eval(args[0].clone())?;
                            let key_num = Self::to_number(&key_val)?;
                            let key_i64 = match key_num {
                                Number::Int(i) => i,
                                Number::Float(f) => f as i64,
                            };
                            let val_to_store = self.eval(args[1].clone())?;
                            let enforced = match elem_type {
                                Some(ref t) => {
                                    Self::coerce_to_declared("array[]", val_to_store, t.clone())?
                                }
                                None => val_to_store,
                            };
                            elements.insert(key_i64, enforced.clone());
                            let new_arr = Value::Array {
                                elements,
                                elem_type,
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, new_arr.clone());
                            }
                            Ok(enforced)
                        }
                        Value::Bubble {
                            mut elements,
                            mut elem_type,
                        } => {
                            if args.is_empty() {
                                return Err(RuntimeError(
                                    "push() on BUBBLE needs at least one value".into(),
                                ));
                            }
                            let mut last = Value::Null;
                            for arg in args {
                                let val = self.eval(arg)?;
                                let enforced = match elem_type {
                                    Some(ref t) => {
                                        Self::coerce_to_declared("bubble[]", val, t.clone())?
                                    }
                                    None => {
                                        let vt = Self::vartype_of(&val);
                                        elem_type = Some(vt);
                                        val
                                    }
                                };
                                last = enforced.clone();
                                elements.push(enforced);
                            }
                            let new_bubble = Value::Bubble {
                                elements,
                                elem_type,
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, new_bubble.clone());
                            }
                            Ok(last)
                        }
                        other => Err(RuntimeError(format!(
                            "push() expects ARRAY or BUBBLE, got {}",
                            other.type_name()
                        ))),
                    },

                    "spitout" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("spitOut() needs 1 key".into()));
                        }
                        let key_val = self.eval(args[0].clone())?;
                        let key_num = Self::to_number(&key_val)?;
                        let key_i64 = match key_num {
                            Number::Int(i) => i,
                            Number::Float(f) => f as i64,
                        };
                        match target_val {
                            Value::Array {
                                mut elements,
                                elem_type,
                            } => {
                                let removed = elements.remove(&key_i64).unwrap_or(Value::Null);
                                let new_arr = Value::Array {
                                    elements,
                                    elem_type,
                                };
                                if let Some(name) = target_ident {
                                    self.set_var(&name, new_arr);
                                }
                                Ok(removed)
                            }
                            Value::Bubble {
                                mut elements,
                                elem_type,
                            } => {
                                let idx = key_i64 as usize;
                                if idx >= elements.len() {
                                    return Err(RuntimeError(
                                        "spitOut() index out of range for BUBBLE".into(),
                                    ));
                                }
                                let removed = elements.remove(idx);
                                let new_bubble = Value::Bubble {
                                    elements,
                                    elem_type,
                                };
                                if let Some(name) = target_ident {
                                    self.set_var(&name, new_bubble);
                                }
                                Ok(removed)
                            }
                            other => Err(RuntimeError(format!(
                                "spitOut() expects ARRAY or BUBBLE, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "dupeme" => match target_val {
                        Value::Array {
                            elements,
                            elem_type,
                        } => Ok(Value::Array {
                            elements,
                            elem_type,
                        }),
                        Value::Bubble {
                            elements,
                            elem_type,
                        } => Ok(Value::Bubble {
                            elements,
                            elem_type,
                        }),
                        other => Err(RuntimeError(format!(
                            "dupeMe() expects ARRAY or BUBBLE, got {}",
                            other.type_name()
                        ))),
                    },

                    "smoosh" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("smoosh() needs 1 argument".into()));
                        }
                        let other = self.eval(args[0].clone())?;

                        match target_val {
                            Value::Array {
                                mut elements,
                                elem_type,
                            } => {
                                let other_elems = match other {
                                    Value::Array { elements, .. } => elements,
                                    other => {
                                        return Err(RuntimeError(format!(
                                            "smoosh() arg must be ARRAY for ARRAY target, got {}",
                                            other.type_name()
                                        )));
                                    }
                                };
                                let mut next_idx = elements.keys().copied().max().unwrap_or(-1) + 1;
                                for (_, v) in other_elems {
                                    let enforced = match &elem_type {
                                        Some(t) => {
                                            Self::coerce_to_declared("array[]", v, t.clone())?
                                        }
                                        None => v,
                                    };
                                    elements.insert(next_idx, enforced);
                                    next_idx += 1;
                                }
                                let merged = Value::Array {
                                    elements,
                                    elem_type,
                                };
                                if let Some(name) = target_ident {
                                    self.set_var(&name, merged.clone());
                                }
                                Ok(merged)
                            }
                            Value::Bubble {
                                mut elements,
                                mut elem_type,
                            } => {
                                match other {
                                    Value::Bubble {
                                        elements: other_elems,
                                        ..
                                    } => {
                                        for v in other_elems {
                                            let enforced = match elem_type {
                                                Some(ref t) => Self::coerce_to_declared(
                                                    "bubble[]",
                                                    v,
                                                    t.clone(),
                                                )?,
                                                None => {
                                                    let vt = Self::vartype_of(&v);
                                                    elem_type = Some(vt);
                                                    v
                                                }
                                            };
                                            elements.push(enforced);
                                        }
                                    }
                                    Value::Array {
                                        elements: other_elems,
                                        ..
                                    } => {
                                        let mut keys: Vec<_> =
                                            other_elems.keys().copied().collect();
                                        keys.sort_unstable();
                                        for k in keys {
                                            let v =
                                                other_elems.get(&k).cloned().unwrap_or(Value::Null);
                                            let enforced = match elem_type {
                                                Some(ref t) => Self::coerce_to_declared(
                                                    "bubble[]",
                                                    v,
                                                    t.clone(),
                                                )?,
                                                None => {
                                                    let vt = Self::vartype_of(&v);
                                                    elem_type = Some(vt);
                                                    v
                                                }
                                            };
                                            elements.push(enforced);
                                        }
                                    }
                                    other => {
                                        return Err(RuntimeError(format!(
                                            "smoosh() expects ARRAY or BUBBLE to merge into BUBBLE, got {}",
                                            other.type_name()
                                        )));
                                    }
                                }
                                let merged = Value::Bubble {
                                    elements,
                                    elem_type,
                                };
                                if let Some(name) = target_ident {
                                    self.set_var(&name, merged.clone());
                                }
                                Ok(merged)
                            }
                            other => Err(RuntimeError(format!(
                                "smoosh() expects ARRAY or BUBBLE, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "pop" => match target_val {
                        Value::Bubble {
                            mut elements,
                            elem_type,
                        } => {
                            let count = elements.len() as i64;
                            elements.clear();
                            let new_bubble = Value::Bubble {
                                elements,
                                elem_type,
                            };
                            if let Some(name) = target_ident {
                                self.set_var(&name, new_bubble);
                            }
                            Ok(Value::Int(count))
                        }
                        other => Err(RuntimeError(format!(
                            "pop() expects BUBBLE, got {}",
                            other.type_name()
                        ))),
                    },

                    "popthat" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("popThat() needs 1 argument".into()));
                        }
                        let needle = self.eval(args[0].clone())?;
                        match target_val {
                            Value::Bubble {
                                mut elements,
                                elem_type,
                            } => {
                                if let Some(pos) = elements
                                    .iter()
                                    .position(|v| Self::values_equal(v, &needle).unwrap_or(false))
                                {
                                    let removed = elements.remove(pos);
                                    let new_bubble = Value::Bubble {
                                        elements,
                                        elem_type,
                                    };
                                    if let Some(name) = target_ident {
                                        self.set_var(&name, new_bubble);
                                    }
                                    Ok(removed)
                                } else {
                                    Err(RuntimeError("popThat() could not find that value".into()))
                                }
                            }
                            other => Err(RuntimeError(format!(
                                "popThat() expects BUBBLE, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "count" => match target_val {
                        Value::Bubble { elements, .. } => Ok(Value::Int(elements.len() as i64)),
                        other => Err(RuntimeError(format!(
                            "count() expects BUBBLE, got {}",
                            other.type_name()
                        ))),
                    },

                    "countthat" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("countThat() needs 1 argument".into()));
                        }
                        let needle = self.eval(args[0].clone())?;
                        match target_val {
                            Value::Bubble { elements, .. } => {
                                let mut c = 0;
                                for v in &elements {
                                    if Self::values_equal(v, &needle).unwrap_or(false) {
                                        c += 1;
                                    }
                                }
                                Ok(Value::Int(c))
                            }
                            other => Err(RuntimeError(format!(
                                "countThat() expects BUBBLE, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "pull" => {
                        if args.len() != 2 {
                            return Err(RuntimeError("pull() needs 2 arguments".into()));
                        }
                        let key_val = self.eval(args[0].clone())?;
                        let key_num = Self::to_number(&key_val)?;
                        let key_i64 = match key_num {
                            Number::Int(i) => i,
                            Number::Float(f) => f as i64,
                        };
                        let new_val = self.eval(args[1].clone())?;

                        match target_val {
                            Value::Array {
                                mut elements,
                                elem_type,
                            } => {
                                let old = elements.remove(&key_i64).unwrap_or(Value::Null);
                                let enforced = match elem_type {
                                    Some(ref t) => {
                                        Self::coerce_to_declared("array[]", new_val, t.clone())?
                                    }
                                    None => new_val,
                                };
                                elements.insert(key_i64, enforced);
                                let new_arr = Value::Array {
                                    elements,
                                    elem_type,
                                };
                                if let Some(name) = target_ident {
                                    self.set_var(&name, new_arr);
                                }
                                Ok(old)
                            }
                            Value::Bubble {
                                mut elements,
                                elem_type,
                            } => {
                                let idx = key_i64 as usize;
                                if idx >= elements.len() {
                                    return Err(RuntimeError(
                                        "pull() index out of range for BUBBLE".into(),
                                    ));
                                }
                                let old = elements.remove(idx);
                                let enforced = match elem_type {
                                    Some(ref t) => {
                                        Self::coerce_to_declared("bubble[]", new_val, t.clone())?
                                    }
                                    None => new_val,
                                };
                                elements.insert(idx, enforced);
                                let new_elem_type = elem_type.clone().or_else(|| {
                                    Some(Self::vartype_of(elements.first().unwrap_or(&Value::Null)))
                                });
                                let new_bubble = Value::Bubble {
                                    elements,
                                    elem_type: new_elem_type,
                                };
                                if let Some(name) = target_ident {
                                    self.set_var(&name, new_bubble);
                                }
                                Ok(old)
                            }
                            ref _other => Err(RuntimeError(format!(
                                "pull() expects ARRAY or BUBBLE, got {}",
                                target_val.type_name()
                            ))),
                        }
                    }

                    "boopit" => {
                        if args.len() != 1 {
                            return Err(RuntimeError("boopIt() needs 1 argument".into()));
                        }
                        let noise = self.eval(args[0].clone())?;
                        let noise_str = match noise {
                            Value::Str(s) => s,
                            other => {
                                return Err(RuntimeError(format!(
                                    "boopIt() arg must be LOTSOFCHARS, got {}",
                                    other.type_name()
                                )));
                            }
                        };
                        match target_val {
                            Value::Str(s) => {
                                Ok(Value::Str(format!("{}-{}", s.to_uppercase(), noise_str)))
                            }
                            other => Err(RuntimeError(format!(
                                "boopIt() expects LOTSOFCHARS, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "wigglewobble" => {
                        if args.len() != 2 {
                            return Err(RuntimeError("wiggleWobble() needs 2 arguments".into()));
                        }
                        let a = Self::to_number(&self.eval(args[0].clone())?)?;
                        let b = Self::to_number(&self.eval(args[1].clone())?)?;
                        let a_f = match a {
                            Number::Int(i) => i as f64,
                            Number::Float(f) => f,
                        };
                        let b_f = match b {
                            Number::Int(i) => i as f64,
                            Number::Float(f) => f,
                        };
                        match target_val {
                            Value::Array { elements, .. } => {
                                let len = elements.len() as f64;
                                Ok(Value::Int((len + a_f - b_f) as i64))
                            }
                            other => Err(RuntimeError(format!(
                                "wiggleWobble() expects ARRAY, got {}",
                                other.type_name()
                            ))),
                        }
                    }

                    "simelar" => {
                        if args.len() != 2 {
                            return Err(RuntimeError("simelar() needs value and threshold".into()));
                        }
                        let other = self.eval(args[0].clone())?;
                        let thresh_val = self.eval(args[1].clone())?;
                        let thresh_num = Self::to_number(&thresh_val)?;
                        let thresh = match thresh_num {
                            Number::Int(i) => i as f64,
                            Number::Float(f) => f,
                        };
                        if !(0.0..=100.0).contains(&thresh) {
                            return Err(RuntimeError(
                                "simelar() threshold must be between 0 and 100".into(),
                            ));
                        }

                        match (&target_val, &other) {
                            (Value::Str(a), Value::Str(b)) => {
                                let max_len = a.chars().count().max(b.chars().count());
                                let score = if max_len == 0 {
                                    100.0
                                } else {
                                    let matches =
                                        a.chars().zip(b.chars()).filter(|(x, y)| x == y).count();
                                    (matches as f64) / (max_len as f64) * 100.0
                                };
                                Ok(Value::Bool(score >= thresh))
                            }
                            _ => {
                                let a_num = Self::to_number(&target_val)?;
                                let b_num = Self::to_number(&other)?;
                                let (af, bf) = match (a_num, b_num) {
                                    (Number::Int(i1), Number::Int(i2)) => (i1 as f64, i2 as f64),
                                    (Number::Int(i1), Number::Float(f2)) => (i1 as f64, f2),
                                    (Number::Float(f1), Number::Int(i2)) => (f1, i2 as f64),
                                    (Number::Float(f1), Number::Float(f2)) => (f1, f2),
                                };
                                let max_mag = af.abs().max(bf.abs()).max(1.0);
                                let diff = (af - bf).abs();
                                let score = (1.0 - (diff / max_mag)).max(0.0) * 100.0;
                                Ok(Value::Bool(score >= thresh))
                            }
                        }
                    }

                    "simelaritys" => {
                        if !args.is_empty() {
                            return Err(RuntimeError("simelaritys() takes no args".into()));
                        }
                        Ok(Value::SimChain(true))
                    }

                    "ensureitexists" => {
                        let path_str = match target_val {
                            Value::Path(p) => p,
                            other => {
                                return Err(RuntimeError(format!(
                                    "ensureItExists() expects PATH, got {}",
                                    other.type_name()
                                )));
                            }
                        };

                        let pb = PathBuf::from(&path_str);

                        if pb.exists() {
                            if let Some(name) = target_ident {
                                self.set_var(&name, Value::Path(path_str.clone()));
                            }
                            return Ok(Value::Path(path_str));
                        }

                        if let Some(parent) = pb.parent() {
                            if !parent.as_os_str().is_empty() {
                                std::fs::create_dir_all(parent).map_err(|e| {
                                    RuntimeError(format!("ensureItExists() failed: {}", e))
                                })?;
                            }
                        }

                        let create_result = if pb.extension().is_some() {
                            std::fs::File::create(&pb).map(|_| ())
                        } else {
                            std::fs::create_dir_all(&pb)
                        };

                        create_result
                            .map_err(|e| RuntimeError(format!("ensureItExists() failed: {}", e)))?;

                        let new_path = pb.to_string_lossy().into_owned();
                        if let Some(name) = target_ident {
                            self.set_var(&name, Value::Path(new_path.clone()));
                        }
                        Ok(Value::Path(new_path))
                    }

                    "wdir" => {
                        let path_str = match target_val {
                            Value::Path(p) => p,
                            other => {
                                return Err(RuntimeError(format!(
                                    "wDir() expects PATH, got {}",
                                    other.type_name()
                                )));
                            }
                        };

                        let pb = PathBuf::from(&path_str);
                        let resolved = if pb.is_absolute() {
                            pb
                        } else {
                            env::current_dir()
                                .map_err(|e| {
                                    RuntimeError(format!("wDir() failed to read cwd: {}", e))
                                })?
                                .join(pb)
                        };
                        let resolved_str = resolved.to_string_lossy().into_owned();
                        if let Some(name) = target_ident {
                            self.set_var(&name, Value::Path(resolved_str.clone()));
                        }
                        Ok(Value::Path(resolved_str))
                    }

                    "hdir" => {
                        let path_str = match target_val {
                            Value::Path(p) => p,
                            other => {
                                return Err(RuntimeError(format!(
                                    "hDir() expects PATH, got {}",
                                    other.type_name()
                                )));
                            }
                        };

                        let home_root = env::var("HOME")
                            .or_else(|_| env::var("USERPROFILE"))
                            .map_err(|_| {
                                RuntimeError("hDir() could not determine home dir".into())
                            })?;

                        let mut base = PathBuf::from(home_root);
                        let tail = PathBuf::from(path_str);
                        let resolved = if tail.is_absolute() {
                            tail
                        } else {
                            base.push(tail);
                            base
                        };

                        let resolved_str = resolved.to_string_lossy().into_owned();
                        if let Some(name) = target_ident {
                            self.set_var(&name, Value::Path(resolved_str.clone()));
                        }
                        Ok(Value::Path(resolved_str))
                    }

                    "ensure" => {
                        let path_str = match target_val {
                            Value::Path(p) => p,
                            other => {
                                return Err(RuntimeError(format!(
                                    "ensure() expects PATH, got {}",
                                    other.type_name()
                                )));
                            }
                        };

                        let pb = PathBuf::from(&path_str);
                        if !pb.exists() {
                            return Err(RuntimeError(format!(
                                "ensure() failed; path does not exist: {}",
                                path_str
                            )));
                        }
                        if let Some(name) = target_ident {
                            self.set_var(&name, Value::Path(path_str.clone()));
                        }
                        Ok(Value::Path(path_str))
                    }

                    other => Err(RuntimeError(format!("Unknown method `{}`", other))),
                }
            }
        }
    }

    fn apply_binary_op(&self, left: Value, op: &str, right: Value) -> RuntimeResult<Value> {
        use Value::*;

        if op == "+" {
            if let (Str(a), Str(b)) = (&left, &right) {
                return Ok(Str(format!("{a}{b}")));
            }
        }

        if op == "==" || op == "!=" {
            if let (Bool(a), Bool(b)) = (&left, &right) {
                return Ok(Bool(if op == "==" { a == b } else { a != b }));
            }
            if let (Str(a), Str(b)) = (&left, &right) {
                return Ok(Bool(if op == "==" { a == b } else { a != b }));
            }
        }

        let left_num = Self::to_number(&left)?;
        let right_num = Self::to_number(&right)?;

        match op {
            "+" => Self::add_numbers(left_num, right_num),
            "-" => Self::sub_numbers(left_num, right_num),
            "*" => Self::mul_numbers(left_num, right_num),
            "/" => Self::div_numbers(left_num, right_num),
            ">" => Ok(Bool(Self::compare_numbers(
                &left_num,
                &right_num,
                |a, b| a > b,
            ))),
            "<" => Ok(Bool(Self::compare_numbers(
                &left_num,
                &right_num,
                |a, b| a < b,
            ))),
            ">=" => Ok(Bool(Self::compare_numbers(
                &left_num,
                &right_num,
                |a, b| a >= b,
            ))),
            "<=" => Ok(Bool(Self::compare_numbers(
                &left_num,
                &right_num,
                |a, b| a <= b,
            ))),
            "==" => Ok(Bool(Self::compare_numbers(
                &left_num,
                &right_num,
                |a, b| a == b,
            ))),
            "!=" => Ok(Bool(Self::compare_numbers(
                &left_num,
                &right_num,
                |a, b| a != b,
            ))),
            _ => Err(RuntimeError(format!("Unknown operator {}", op))),
        }
    }

    pub(crate) fn to_number(value: &Value) -> RuntimeResult<Number> {
        match value {
            Value::Int(v) => Ok(Number::Int(*v)),
            Value::Float(v) => Ok(Number::Float(*v)),
            Value::Byte(v) => Ok(Number::Int(*v as i64)),
            Value::Null => Ok(Number::Int(0)),
            Value::Array { .. } => Err(RuntimeError("Expected numeric type, got ARRAY".into())),
            Value::Bubble { .. } => Err(RuntimeError("Expected numeric type, got BUBBLE".into())),
            Value::Path(_) => Err(RuntimeError("Expected numeric type, got PATH".into())),
            other => Err(RuntimeError(format!(
                "Expected numeric type, got {}",
                other.type_name()
            ))),
        }
    }

    fn add_numbers(left: Number, right: Number) -> RuntimeResult<Value> {
        match (left, right) {
            (Number::Float(a), Number::Float(b)) => Ok(Value::Float(a + b)),
            (Number::Float(a), Number::Int(b)) => Ok(Value::Float(a + b as f64)),
            (Number::Int(a), Number::Float(b)) => Ok(Value::Float(a as f64 + b)),
            (Number::Int(a), Number::Int(b)) => Ok(Value::Int(a + b)),
        }
    }

    fn sub_numbers(left: Number, right: Number) -> RuntimeResult<Value> {
        match (left, right) {
            (Number::Float(a), Number::Float(b)) => Ok(Value::Float(a - b)),
            (Number::Float(a), Number::Int(b)) => Ok(Value::Float(a - b as f64)),
            (Number::Int(a), Number::Float(b)) => Ok(Value::Float(a as f64 - b)),
            (Number::Int(a), Number::Int(b)) => Ok(Value::Int(a - b)),
        }
    }

    fn mul_numbers(left: Number, right: Number) -> RuntimeResult<Value> {
        match (left, right) {
            (Number::Float(a), Number::Float(b)) => Ok(Value::Float(a * b)),
            (Number::Float(a), Number::Int(b)) => Ok(Value::Float(a * b as f64)),
            (Number::Int(a), Number::Float(b)) => Ok(Value::Float(a as f64 * b)),
            (Number::Int(a), Number::Int(b)) => Ok(Value::Int(a * b)),
        }
    }

    fn div_numbers(left: Number, right: Number) -> RuntimeResult<Value> {
        match (left, right) {
            (_, Number::Float(b)) if b == 0.0 => Err(RuntimeError("Division by zero".into())),
            (_, Number::Int(b)) if b == 0 => Err(RuntimeError("Division by zero".into())),
            (Number::Float(a), Number::Float(b)) => Ok(Value::Float(a / b)),
            (Number::Float(a), Number::Int(b)) => Ok(Value::Float(a / b as f64)),
            (Number::Int(a), Number::Float(b)) => Ok(Value::Float(a as f64 / b)),
            (Number::Int(a), Number::Int(b)) => Ok(Value::Float(a as f64 / b as f64)),
        }
    }

    fn compare_numbers<F>(left: &Number, right: &Number, cmp: F) -> bool
    where
        F: Fn(f64, f64) -> bool,
    {
        let (a, b) = match (left, right) {
            (Number::Float(a), Number::Float(b)) => (*a, *b),
            (Number::Float(a), Number::Int(b)) => (*a, *b as f64),
            (Number::Int(a), Number::Float(b)) => (*a as f64, *b),
            (Number::Int(a), Number::Int(b)) => (*a as f64, *b as f64),
        };

        cmp(a, b)
    }

    fn values_equal(left: &Value, right: &Value) -> RuntimeResult<bool> {
        match (left, right) {
            (Value::Str(a), Value::Str(b)) => Ok(a == b),
            (Value::Bool(a), Value::Bool(b)) => Ok(a == b),
            (Value::Int(_), _) | (Value::Float(_), _) | (Value::Byte(_), _) | (_, Value::Int(_)) | (_, Value::Float(_)) | (_, Value::Byte(_)) => {
                let lnum = Self::to_number(left)?;
                let rnum = Self::to_number(right)?;
                Ok(Self::compare_numbers(&lnum, &rnum, |a, b| (a - b).abs() < std::f64::EPSILON))
            }
            _ => Err(RuntimeError("Simelar cases must be comparable types (NUMNUM/FLOWTING/SMOL, LOTSOFCHARS, or BOOL)".into())),
        }
    }

    fn strings_conflict(left: &str, right: &str) -> bool {
        if left.len() != right.len() {
            return true;
        }

        for (a, b) in left.chars().zip(right.chars()) {
            if a != b {
                return true;
            }
        }
        false
    }

    fn merge_strings(left: &str, right: &str, mode: &str) -> RuntimeResult<String> {
        let mode_norm = mode.to_lowercase();

        if mode_norm == "shifted" {
            return Ok(format!("{left}{right}"));
        }

        let lchars: Vec<char> = left.chars().collect();
        let rchars: Vec<char> = right.chars().collect();
        let max_len = lchars.len().max(rchars.len());
        let mut out = String::new();

        for i in 0..max_len {
            let lc = lchars.get(i).copied();
            let rc = rchars.get(i).copied();

            match (lc, rc) {
                (Some(a), Some(b)) if a == b => {
                    out.push(a);
                    continue;
                }
                _ => match mode_norm.as_str() {
                    "left" => {
                        if let Some(a) = lc {
                            out.push(a);
                        }
                    }
                    "right" => {
                        if let Some(b) = rc {
                            out.push(b);
                        }
                    }
                    "both" => {
                        if let Some(a) = lc {
                            out.push(a);
                        }
                        if let Some(b) = rc {
                            out.push(b);
                        }
                    }
                    "upper" => {
                        let ch = lc.or(rc).unwrap_or(' ');
                        out.push(ch.to_ascii_uppercase());
                    }
                    "lower" => {
                        let ch = lc.or(rc).unwrap_or(' ');
                        out.push(ch.to_ascii_lowercase());
                    }
                    "blank" => {}
                    "xmerge" => out.push('X'),
                    "hash" => out.push('#'),
                    other => {
                        return Err(RuntimeError(format!("Unknown merge() mode `{}`", other)));
                    }
                },
            }
        }

        Ok(out)
    }
}

#[derive(Debug)]
pub(crate) enum Number {
    Int(i64),
    Float(f64),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Expr, VarType};
    use std::collections::{HashMap, HashSet};

    #[test]
    fn arithmetic_with_mixed_numeric_types() {
        let mut interp = Interpreter::new();
        interp.globals.insert("rate".into(), Value::Float(3.0));
        interp.globals.insert("mask".into(), Value::Byte(255));

        let expr = Expr::BinaryOp {
            left: Box::new(Expr::Identifier("rate".into())),
            op: "+".to_string(),
            right: Box::new(Expr::Identifier("mask".into())),
        };

        let result = interp.eval(expr).unwrap();
        assert_eq!(result, Value::Float(258.0));
    }

    #[test]
    fn byte_assignment_enforces_range() {
        let mut interp = Interpreter::new();
        let stmt = Statement::VarDecl {
            name: "x".to_string(),
            var_type: VarType::Byte,
            value: Expr::Number(300),
            lonely: false,
        };

        let err = interp.execute(stmt).unwrap_err();
        assert!(err.0.contains("SMOL"));
    }

    #[test]
    fn comparisons_return_bool() {
        let mut interp = Interpreter::new();
        let expr = Expr::BinaryOp {
            left: Box::new(Expr::Number(2)),
            op: "<".to_string(),
            right: Box::new(Expr::Number(5)),
        };

        let result = interp.eval(expr).unwrap();
        assert_eq!(result, Value::Bool(true));
    }

    #[test]
    fn division_with_ints_returns_float() {
        let mut interp = Interpreter::new();
        let expr = Expr::BinaryOp {
            left: Box::new(Expr::Number(1)),
            op: "/".to_string(),
            right: Box::new(Expr::Number(2)),
        };

        let result = interp.eval(expr).unwrap();
        assert_eq!(result, Value::Float(0.5));
    }

    #[test]
    fn float_literal_eval() {
        let mut interp = Interpreter::new();
        let expr = Expr::FloatLiteral(1.25);
        let result = interp.eval(expr).unwrap();
        assert_eq!(result, Value::Float(1.25));
    }

    #[test]
    fn bubble_push_variadic_and_pull_replace() {
        let mut interp = Interpreter::new();
        interp.globals.insert(
            "bub".into(),
            Value::Bubble {
                elements: Vec::new(),
                elem_type: None,
            },
        );

        let push_expr = Expr::MethodCall {
            target: Box::new(Expr::Identifier("bub".into())),
            name: "push".into(),
            args: vec![Expr::Number(1), Expr::Number(2), Expr::Number(3)],
        };
        let _ = interp.eval(push_expr).unwrap();

        if let Value::Bubble { elements, .. } = interp.globals.get("bub").unwrap() {
            assert_eq!(elements.len(), 3);
            assert_eq!(elements[0], Value::Int(1));
            assert_eq!(elements[2], Value::Int(3));
        } else {
            panic!("bub not bubble");
        }

        let pull_expr = Expr::MethodCall {
            target: Box::new(Expr::Identifier("bub".into())),
            name: "pull".into(),
            args: vec![Expr::Number(1), Expr::Number(99)],
        };
        let old = interp.eval(pull_expr).unwrap();
        assert_eq!(old, Value::Int(2));
        if let Value::Bubble { elements, .. } = interp.globals.get("bub").unwrap() {
            assert_eq!(elements.len(), 3);
            assert_eq!(elements[1], Value::Int(99));
        }
    }

    #[test]
    fn bubble_smoosh_array() {
        let mut interp = Interpreter::new();
        interp.globals.insert(
            "bub".into(),
            Value::Bubble {
                elements: vec![Value::Int(1), Value::Int(2)],
                elem_type: Some(VarType::Int),
            },
        );
        let mut arr_elems = HashMap::new();
        arr_elems.insert(0, Value::Int(3));
        arr_elems.insert(1, Value::Int(4));
        interp.globals.insert(
            "arr".into(),
            Value::Array {
                elements: arr_elems,
                elem_type: Some(VarType::Int),
            },
        );

        let smoosh_expr = Expr::MethodCall {
            target: Box::new(Expr::Identifier("bub".into())),
            name: "smoosh".into(),
            args: vec![Expr::Identifier("arr".into())],
        };
        let _ = interp.eval(smoosh_expr).unwrap();

        if let Value::Bubble { elements, .. } = interp.globals.get("bub").unwrap() {
            assert_eq!(elements.len(), 4);
            assert_eq!(elements[0], Value::Int(1));
            assert_eq!(elements[3], Value::Int(4));
        }
    }

    #[test]
    fn assignment_updates_existing_variable() {
        let mut interp = Interpreter::new();
        let _ = interp.execute(Statement::VarDecl {
            name: "x".to_string(),
            var_type: VarType::Int,
            value: Expr::Number(1),
            lonely: false,
        });

        let _ = interp.execute(Statement::Assign {
            name: "x".to_string(),
            value: Expr::BinaryOp {
                left: Box::new(Expr::Identifier("x".into())),
                op: "+".to_string(),
                right: Box::new(Expr::Number(1)),
            },
        });

        assert_eq!(interp.globals.get("x"), Some(&Value::Int(2)));
    }

    #[test]
    fn assignment_to_unknown_variable_errors() {
        let mut interp = Interpreter::new();
        let err = interp
            .execute(Statement::Assign {
                name: "x".to_string(),
                value: Expr::Number(1),
            })
            .unwrap_err();
        assert!(err.0.contains("unknown variable"));
    }

    #[test]
    fn trycatch_commits_module_state_after_success() {
        let mut interp = Interpreter::new();
        interp.modules_local.push(HashSet::new());

        let stmt = Statement::TryCatch {
            try_block: vec![Statement::Import("calculator".to_string())],
            handlers: vec![CatchClause {
                condition: None,
                body: vec![],
            }],
        };

        let _ = interp.execute(stmt).unwrap();
        assert!(interp.modules_local[0].contains("calculator"));
    }

    #[test]
    fn struct_methods_reject_arguments() {
        let mut methods = HashMap::new();
        methods.insert(
            "ping".to_string(),
            (
                FunctionDecl {
                    name: "ping".to_string(),
                    return_type: ReturnType::Null,
                    visibility: Visibility::Pub,
                    exec_type: ExecType::Night,
                    master: false,
                    body: vec![Statement::Return(None)],
                },
                true,
            ),
        );

        let mut interp = Interpreter::new();
        interp.globals.insert(
            "s".to_string(),
            Value::Struct {
                name: "S".to_string(),
                fields: HashMap::new(),
                privates: HashSet::new(),
                methods,
            },
        );

        let err = interp
            .eval(Expr::MethodCall {
                target: Box::new(Expr::Identifier("s".into())),
                name: "ping".into(),
                args: vec![Expr::Number(123)],
            })
            .unwrap_err();
        assert!(err.0.contains("do not take arguments"));
    }
}
