#[derive(Debug, Clone)]
pub enum Expr {
    Number(i64),
    StringLiteral(String),
    BoolLiteral(bool),
    Identifier(String),
    FunctionCall(String),
    StructLiteral {
        name: String,
        args: Vec<Expr>,
    },
    RegisterLoad(String),
    MethodCall {
        target: Box<Expr>,
        name: String,
        args: Vec<Expr>,
    },
    Property {
        target: Box<Expr>,
        name: String,
    },
    MergeConflict {
        left: Box<Expr>,
        right: Box<Expr>,
        mode: Option<Box<Expr>>,
    },
    ArrayLiteral,
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
    BinaryOp {
        left: Box<Expr>,
        op: String,
        right: Box<Expr>,
    },
    /// `<expr>.swollow(<fallback>)` — if expr errors, use fallback
    Swallow {
        expr: Box<Expr>,
        fallback: Box<Expr>,
    },
}

#[derive(Debug, Clone)]
pub struct CatchClause {
    /// None  => plain `findOut { ... }`
    /// Some  => `findOut IfThis <expr> ThenThat { ... }`
    pub condition: Option<Expr>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VarType {
    Int,            // NUMNUM
    String,         // LOTSOFCHARS
    Float,          // FLOWTING
    Byte,           // SMOL
    Bool,           // BOOL
    Null,           // NULL
    Custom(String), // struct names
    Bubble,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReturnType {
    Int,
    String,
    Float,
    Byte,
    Bool,
    Null,
    Custom(String),
    Bubble,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Pub,
    NotPub,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecType {
    Day,
    Midday,
    Night,
    Midnight,
}

#[derive(Debug, Clone)]
pub struct FunctionDecl {
    pub name: String,
    pub return_type: ReturnType,
    pub visibility: Visibility,
    pub exec_type: ExecType,
    pub master: bool,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub var_type: VarType,
    pub value: Expr,
    pub is_pub: bool,
}

#[derive(Debug, Clone)]
pub struct StructDecl {
    pub name: String,
    pub fields: Vec<StructField>,
    pub methods: Vec<FunctionDecl>,
}

#[derive(Debug, Clone)]
pub enum Statement {
    Print(Expr),
    ExprStmt(Expr),

    If {
        condition: Expr,
        body: Vec<Statement>,
        else_branch: Option<Box<Statement>>,
    },

    /// Used for `nevermind { ... }` in your if syntax
    Else(Vec<Statement>),

    /// `loop <expr> daloop { ... }`
    While {
        condition: Expr,
        body: Vec<Statement>,
    },

    /// `ForEvery varav TYPE name IN <expr> daloop { ... }`
    ForEach {
        name: String,
        var_type: VarType,
        array: Expr,
        body: Vec<Statement>,
    },

    /// `Simelar <expr> { value -> { ... } lascht -> { ... } }`
    Switch {
        target: Expr,
        branches: Vec<(Expr, Vec<Statement>)>,
        default: Option<Vec<Statement>>,
    },

    Break,
    Continue,

    /// `return <expr?>`
    Return(Option<Expr>),

    /// `GimmeThat <module>`
    Import(String),

    /// `forgor ( init , condition , increment ) daloop { ... }`
    For {
        init: Option<Box<Statement>>,
        condition: Option<Expr>,
        increment: Option<Box<Statement>>,
        body: Vec<Statement>,
    },

    /// `name[expr] $ expr`
    AssignIndex {
        name: String,
        index: Expr,
        value: Expr,
    },

    /// `varav TYPE name $ expr`
    VarDecl {
        name: String,
        var_type: VarType,
        value: Expr,
        lonely: bool,
    },

    /// `fuckAround { ... } findOut ...`
    TryCatch {
        try_block: Vec<Statement>,
        handlers: Vec<CatchClause>, // supports chained findOut handlers
    },
}

#[derive(Debug, Clone)]
pub struct Program {
    pub functions: Vec<FunctionDecl>,
    pub structs: Vec<StructDecl>,
    pub register_decls: Vec<RegisterDecl>,
    pub register_loads: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RegisterDecl {
    pub name: String,
    pub funcs: Vec<String>,
}
