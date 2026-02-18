use crate::ast::{
    CatchClause, ExecType, Expr, FunctionDecl, Program, RegisterDecl, ReturnType, Statement,
    StructDecl, StructField, VarType, Visibility,
};
use crate::token::Token;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::Eof)
    }

    fn peek_next(&self) -> &Token {
        self.tokens.get(self.pos + 1).unwrap_or(&Token::Eof)
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn expect(&mut self, expected: Token, msg: &str) {
        if std::mem::discriminant(self.current()) != std::mem::discriminant(&expected) {
            panic!("{} (found {:?})", msg, self.current());
        }
        self.advance();
    }

    fn skip_newlines(&mut self) {
        while matches!(self.current(), Token::NewLine) {
            self.advance();
        }
    }

    pub fn parse(&mut self) -> Program {
        let mut functions = Vec::new();
        let mut structs = Vec::new();
        let mut register_decls = Vec::new();
        let mut register_loads = Vec::new();

        while !matches!(self.current(), Token::Eof) {
            match self.current() {
                Token::NewLine => self.advance(),
                Token::KeywordFortnight => functions.push(self.parse_function()),
                Token::KeywordStruct => structs.push(self.parse_struct()),
                Token::Identifier(name) if name == "SOURCE.REGISTER.REG" => {
                    let reg = self.parse_register_decl();
                    register_decls.push(reg);
                }
                Token::Identifier(name) if name == "SOURCE.REGISTER.LOAD" => {
                    self.advance();
                    self.expect(Token::LeftParen, "Expected '(' after SOURCE.REGISTER.LOAD");
                    let name_expr = self.parse_expression();
                    self.expect(Token::RightParen, "Expected ')' after register name");
                    match name_expr {
                        Expr::StringLiteral(s) => register_loads.push(s),
                        _ => panic!("Register name must be a string literal"),
                    }
                }
                Token::KeywordGimmeThat => {
                    let _ = self.parse_import();
                }
                Token::KeywordForgor => {
                    let _ = self.parse_for();
                }
                _ => self.advance(),
            }
        }

        Program {
            functions,
            structs,
            register_decls,
            register_loads,
        }
    }

    fn parse_register_decl(&mut self) -> RegisterDecl {
        self.advance();
        self.expect(Token::LeftParen, "Expected '(' after SOURCE.REGISTER.REG");
        let name_expr = self.parse_expression();
        self.expect(Token::RightParen, "Expected ')' after register name");
        let reg_name = match name_expr {
            Expr::StringLiteral(s) => s,
            _ => panic!("Register name must be a string literal"),
        };
        self.expect(Token::LeftBrace, "Expected '{' after register name");
        let mut funcs = Vec::new();
        while !matches!(self.current(), Token::RightBrace | Token::Eof) {
            match self.current() {
                Token::Identifier(n) => {
                    funcs.push(n.clone());
                    self.advance();
                }
                Token::Comma | Token::NewLine => {
                    self.advance();
                }
                _ => {
                    self.advance();
                }
            }
        }
        self.expect(Token::RightBrace, "Expected '}' to close register block");
        RegisterDecl {
            name: reg_name,
            funcs,
        }
    }

    fn parse_function(&mut self) -> FunctionDecl {
        self.parse_function_with_owner(None)
    }

    fn parse_function_with_owner(&mut self, owner: Option<String>) -> FunctionDecl {
        let _ = owner;
        self.advance();

        let return_type = match self.current() {
            Token::TypeInt => {
                self.advance();
                ReturnType::Int
            }
            Token::TypeString => {
                self.advance();
                ReturnType::String
            }
            Token::TypeFloat => {
                self.advance();
                ReturnType::Float
            }
            Token::TypeByte => {
                self.advance();
                ReturnType::Byte
            }
            Token::TypeBool => {
                self.advance();
                ReturnType::Bool
            }
            Token::TypeNull => {
                self.advance();
                ReturnType::Null
            }
            Token::KeywordBubble => {
                self.advance();
                ReturnType::Bubble
            }
            Token::Identifier(n) => {
                let name = n.clone();
                self.advance();
                ReturnType::Custom(name)
            }
            Token::BoolLiteral(_) => {
                panic!("Use BOOL type token for returns (not literal)")
            }
            _ => panic!("Expected return type after 'fortnight'"),
        };

        let visibility = match self.current() {
            Token::KeywordPub => Visibility::Pub,
            Token::KeywordNotPub => Visibility::NotPub,
            _ => panic!("Expected 'pub' or 'notPub' after return type"),
        };
        self.advance();

        self.expect(Token::KeywordLet, "Expected 'let' before execution type");

        let exec_type = match self.current() {
            Token::KeywordDay => ExecType::Day,
            Token::KeywordMidday => ExecType::Midday,
            Token::KeywordNight => ExecType::Night,
            Token::KeywordMidnight => ExecType::Midnight,
            _ => panic!("Expected execution type (day/midday/night/midnight)"),
        };
        self.advance();

        let master = if let Token::KeywordMaster = self.current() {
            self.advance();
            true
        } else {
            false
        };

        let name = match self.current() {
            Token::Identifier(n) => {
                let id = n.clone();
                self.advance();
                id
            }
            _ => panic!("Expected function name"),
        };

        self.expect(Token::LeftBrace, "Expected '{' to start function body");
        let body = self.parse_block();

        FunctionDecl {
            name,
            return_type,
            visibility,
            exec_type,
            master,
            body,
        }
    }

    fn parse_block(&mut self) -> Vec<Statement> {
        let mut body = Vec::new();

        while !matches!(self.current(), Token::RightBrace | Token::Eof) {
            match self.current() {
                Token::NewLine => self.advance(),
                Token::KeywordPrint => body.push(self.parse_print()),
                Token::KeywordIf => body.push(self.parse_if()),
                Token::KeywordForgor => body.push(self.parse_for()),
                Token::KeywordLoop => body.push(self.parse_loop()),
                Token::KeywordForEvery => body.push(self.parse_forevery()),
                Token::KeywordSimelar => body.push(self.parse_switch()),
                Token::VarDef => body.push(self.parse_var()),
                Token::KeywordFuckAround => body.push(self.parse_trycatch()),
                Token::KeywordReturn => body.push(self.parse_return()),
                Token::KeywordIAmOut => {
                    self.advance();
                    body.push(Statement::Break);
                }
                Token::KeywordNahNextOne => {
                    self.advance();
                    body.push(Statement::Continue);
                }
                Token::KeywordGimmeThat => body.push(self.parse_import()),
                Token::KeywordCall | Token::Identifier(_) => {
                    if let Some(assign) = self.try_parse_index_assign() {
                        body.push(assign);
                    } else if let Some(assign) = self.try_parse_assign() {
                        body.push(assign);
                    } else {
                        let expr = self.parse_expression();
                        body.push(Statement::ExprStmt(expr));
                    }
                }
                _ => self.advance(),
            }
        }

        self.expect(Token::RightBrace, "Expected '}' at end of block");
        body
    }

    fn parse_for(&mut self) -> Statement {
        self.advance();
        self.expect(Token::LeftParen, "Expected '(' after forgor");

        let init = if matches!(self.current(), Token::Comma) {
            None
        } else if matches!(self.current(), Token::VarDef) {
            Some(Box::new(self.parse_var()))
        } else if let Some(assign) = self.try_parse_assign() {
            Some(Box::new(assign))
        } else {
            let expr = self.parse_expression();
            Some(Box::new(Statement::ExprStmt(expr)))
        };

        self.expect(Token::Comma, "Expected ',' after for init");

        let condition = if matches!(self.current(), Token::Comma) {
            None
        } else {
            Some(self.parse_expression())
        };

        self.expect(Token::Comma, "Expected ',' after for condition");

        let increment = if matches!(self.current(), Token::RightParen) {
            None
        } else if matches!(self.current(), Token::VarDef) {
            Some(Box::new(self.parse_var()))
        } else if let Some(assign) = self.try_parse_assign() {
            Some(Box::new(assign))
        } else {
            let expr = self.parse_expression();
            Some(Box::new(Statement::ExprStmt(expr)))
        };

        self.expect(Token::RightParen, "Expected ')' to close forgor header");

        self.expect(
            Token::KeywordDaLoop,
            "Expected 'daloop' after forgor header",
        );
        self.expect(Token::LeftBrace, "Expected '{' to start forgor body");
        let body = self.parse_block();

        Statement::For {
            init,
            condition,
            increment,
            body,
        }
    }

    fn parse_import(&mut self) -> Statement {
        self.advance();
        let name = match self.current() {
            Token::Identifier(n) => {
                let s = n.clone();
                self.advance();
                s
            }
            _ => panic!("Expected module name after GimmeThat"),
        };
        Statement::Import(name)
    }

    fn try_parse_index_assign(&mut self) -> Option<Statement> {
        let start_pos = self.pos;

        let name = match self.current() {
            Token::Identifier(n) => {
                let id = n.clone();
                self.advance();
                id
            }
            _ => return None,
        };

        if !matches!(self.current(), Token::LeftBracket) {
            self.pos = start_pos;
            return None;
        }

        self.advance();
        let idx = self.parse_expression();
        if !matches!(self.current(), Token::RightBracket) {
            self.pos = start_pos;
            return None;
        }
        self.advance();

        if !matches!(self.current(), Token::Assign) {
            self.pos = start_pos;
            return None;
        }
        self.advance();

        let value = self.parse_expression();

        Some(Statement::AssignIndex {
            name,
            index: idx,
            value,
        })
    }

    fn try_parse_assign(&mut self) -> Option<Statement> {
        let start_pos = self.pos;

        let name = match self.current() {
            Token::Identifier(n) => {
                let id = n.clone();
                self.advance();
                id
            }
            _ => return None,
        };

        if !matches!(self.current(), Token::Assign) {
            self.pos = start_pos;
            return None;
        }

        self.advance();
        let value = self.parse_expression();
        Some(Statement::Assign { name, value })
    }

    fn parse_print(&mut self) -> Statement {
        self.advance();

        match self.current() {
            Token::StringLiteral(s) => {
                let text = s.clone();
                self.advance();
                Statement::Print(Expr::StringLiteral(text))
            }
            Token::LeftParen => {
                self.advance();
                let expr = self.parse_expression();
                self.expect(Token::RightParen, "Expected ')' after print expression");
                Statement::Print(expr)
            }
            _ => panic!("Expected string literal or '(' after 'print'"),
        }
    }

    fn parse_if(&mut self) -> Statement {
        self.advance();

        let condition = self.parse_expression();

        self.expect(Token::KeywordThen, "Expected 'ThenThat' after if condition");

        self.expect(Token::LeftBrace, "Expected '{' after 'ThenThat' in if");

        let body = self.parse_block();
        let mut else_branch: Option<Box<Statement>> = None;

        while matches!(self.current(), Token::NewLine) {
            self.advance();
        }

        if let Token::KeywordNevermind = self.current() {
            self.advance();

            if let Token::KeywordIf = self.current() {
                let nested_if = self.parse_if();
                else_branch = Some(Box::new(nested_if));
            } else {
                self.expect(Token::LeftBrace, "Expected '{' after 'nevermind'");
                let else_body = self.parse_block();
                else_branch = Some(Box::new(Statement::Else(else_body)));
            }
        }

        Statement::If {
            condition,
            body,
            else_branch,
        }
    }

    fn parse_loop(&mut self) -> Statement {
        self.advance();

        let condition = self.parse_expression();

        self.expect(
            Token::KeywordDaLoop,
            "Expected 'daloop' after loop condition",
        );

        self.expect(Token::LeftBrace, "Expected '{' after 'daloop'");

        let body = self.parse_block();

        Statement::While { condition, body }
    }

    fn parse_forevery(&mut self) -> Statement {
        self.advance();
        self.expect(Token::VarDef, "Expected varav/varvar after ForEvery");

        let var_type = match self.current() {
            Token::TypeInt => {
                self.advance();
                VarType::Int
            }
            Token::TypeString => {
                self.advance();
                VarType::String
            }
            Token::TypeFloat => {
                self.advance();
                VarType::Float
            }
            Token::TypeByte => {
                self.advance();
                VarType::Byte
            }
            Token::TypeBool => {
                self.advance();
                VarType::Bool
            }
            Token::TypeNull => {
                self.advance();
                VarType::Null
            }
            Token::KeywordBubble => {
                self.advance();
                VarType::Bubble
            }
            Token::Identifier(n) => {
                let name = n.clone();
                self.advance();
                VarType::Custom(name)
            }
            _ => panic!("Expected type after varav in ForEvery"),
        };

        let name = match self.current() {
            Token::Identifier(n) => {
                let id = n.clone();
                self.advance();
                id
            }
            _ => panic!("Expected identifier after type in ForEvery"),
        };

        self.expect(Token::KeywordIn, "Expected IN after variable in ForEvery");

        let array_expr = self.parse_expression();

        self.expect(
            Token::KeywordDaLoop,
            "Expected 'daloop' after ForEvery condition",
        );
        self.expect(Token::LeftBrace, "Expected '{' after 'daloop'");

        let body = self.parse_block();

        Statement::ForEach {
            name,
            var_type,
            array: array_expr,
            body,
        }
    }

    fn parse_switch(&mut self) -> Statement {
        self.advance();
        let target = self.parse_expression();
        self.expect(Token::LeftBrace, "Expected '{' after Simelar expression");

        let mut branches = Vec::new();
        let mut default = None;

        while !matches!(self.current(), Token::RightBrace | Token::Eof) {
            match self.current() {
                Token::NewLine => {
                    self.advance();
                }
                Token::KeywordLascht => {
                    self.advance();
                    self.expect(Token::Arrow, "Expected '->' after lascht");
                    self.expect(Token::LeftBrace, "Expected '{' to start lascht body");
                    let body = self.parse_block();
                    default = Some(body);
                }
                _ => {
                    let case_expr = self.parse_expression();
                    self.expect(Token::Arrow, "Expected '->' after case value");
                    self.expect(Token::LeftBrace, "Expected '{' to start case body");
                    let body = self.parse_block();
                    branches.push((case_expr, body));
                }
            }
        }

        self.expect(Token::RightBrace, "Expected '}' to close Simelar");

        Statement::Switch {
            target,
            branches,
            default,
        }
    }

    fn parse_var(&mut self) -> Statement {
        self.advance();

        let lonely = if let Token::KeywordLonely = self.current() {
            self.advance();
            true
        } else {
            false
        };

        let (name, var_type, value) = self.parse_var_decl_core(false);

        Statement::VarDecl {
            name,
            var_type,
            value,
            lonely,
        }
    }

    fn parse_struct(&mut self) -> StructDecl {
        self.advance();
        let name = match self.current() {
            Token::Identifier(n) => {
                let s = n.clone();
                self.advance();
                s
            }
            _ => panic!("Expected struct name after 'struct'"),
        };

        self.expect(Token::LeftBrace, "Expected '{' after struct name");

        let mut fields = Vec::new();
        let mut methods = Vec::new();
        while !matches!(self.current(), Token::RightBrace | Token::Eof) {
            match self.current() {
                Token::NewLine => {
                    self.advance();
                }
                Token::KeywordPub | Token::KeywordNotPub => {
                    let is_pub = matches!(self.current(), Token::KeywordPub);
                    self.advance();

                    match self.current() {
                        Token::VarDef => {
                            let (name, var_type, value) = self.parse_var_decl_core(true);
                            fields.push(StructField {
                                name,
                                var_type,
                                value,
                                is_pub,
                            });
                        }
                        Token::KeywordFortnight => {
                            let mut func = self.parse_function_with_owner(Some(name.clone()));
                            func.visibility = if is_pub {
                                Visibility::Pub
                            } else {
                                Visibility::NotPub
                            };
                            methods.push(func);
                        }
                        _ => panic!("Expected var or fortnight inside struct"),
                    }
                }
                Token::KeywordFortnight => {
                    let func = self.parse_function_with_owner(Some(name.clone()));
                    methods.push(func);
                }
                _ => {
                    self.advance();
                }
            }
        }

        self.expect(Token::RightBrace, "Expected '}' at end of struct");

        StructDecl {
            name,
            fields,
            methods,
        }
    }

    fn parse_var_decl_core(&mut self, expect_keyword: bool) -> (String, VarType, Expr) {
        if expect_keyword {
            self.expect(Token::VarDef, "Expected 'varav'/'varvar'");
        }

        let var_type = match self.current() {
            Token::TypeInt => {
                self.advance();
                VarType::Int
            }
            Token::TypeString => {
                self.advance();
                VarType::String
            }
            Token::TypeFloat => {
                self.advance();
                VarType::Float
            }
            Token::TypeByte => {
                self.advance();
                VarType::Byte
            }
            Token::TypeBool => {
                self.advance();
                VarType::Bool
            }
            Token::TypeNull => {
                self.advance();
                VarType::Null
            }
            Token::KeywordBubble => {
                self.advance();
                VarType::Bubble
            }
            Token::Identifier(n) => {
                let name = n.clone();
                self.advance();
                VarType::Custom(name)
            }
            _ => panic!("Expected type after var"),
        };

        let name = match self.current() {
            Token::Identifier(n) => {
                let id = n.clone();
                self.advance();
                id
            }
            _ => panic!("Expected identifier after type"),
        };

        self.expect(Token::Assign, "Expected '$' in variable declaration");

        let value = self.parse_expression();

        (name, var_type, value)
    }

    fn parse_trycatch(&mut self) -> Statement {
        self.advance();

        self.expect(Token::LeftBrace, "Expected '{' after 'fuckAround'");

        let try_block = self.parse_block();

        let mut handlers = Vec::new();

        while let Token::KeywordFindOut = self.current() {
            self.advance();

            let condition = if let Token::KeywordIf = self.current() {
                self.advance();
                let cond_expr = self.parse_expression();
                self.expect(
                    Token::KeywordThen,
                    "Expected 'ThenThat' after findOut condition",
                );
                Some(cond_expr)
            } else {
                None
            };

            self.expect(Token::LeftBrace, "Expected '{' after 'findOut'");
            let body = self.parse_block();

            handlers.push(CatchClause { condition, body });
        }

        if handlers.is_empty() {
            panic!("'fuckAround' must be followed by at least one 'findOut'");
        }

        Statement::TryCatch {
            try_block,
            handlers,
        }
    }

    fn parse_return(&mut self) -> Statement {
        self.advance();

        if matches!(self.current(), Token::RightBrace | Token::NewLine) {
            return Statement::Return(None);
        }

        let expr = self.parse_expression();
        Statement::Return(Some(expr))
    }

    pub fn parse_expression(&mut self) -> Expr {
        self.skip_newlines();
        self.parse_comparison()
    }

    fn parse_comparison(&mut self) -> Expr {
        let mut expr = self.parse_term();

        loop {
            self.skip_newlines();

            if !matches!(
                self.current(),
                Token::GreaterThan
                    | Token::LessThan
                    | Token::GreaterEqual
                    | Token::LessEqual
                    | Token::EqualEqual
                    | Token::NotEqual
            ) {
                break;
            }

            let op = match self.current() {
                Token::GreaterThan => ">",
                Token::LessThan => "<",
                Token::GreaterEqual => ">=",
                Token::LessEqual => "<=",
                Token::EqualEqual => "==",
                Token::NotEqual => "!=",
                _ => unreachable!(),
            }
            .to_string();

            self.advance();
            let right = self.parse_term();

            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        expr
    }

    fn parse_term(&mut self) -> Expr {
        let mut expr = self.parse_factor();

        loop {
            self.skip_newlines();

            if !matches!(self.current(), Token::Plus | Token::Minus) {
                break;
            }

            let op = match self.current() {
                Token::Plus => "+",
                Token::Minus => "-",
                _ => unreachable!(),
            }
            .to_string();

            self.advance();
            let right = self.parse_factor();

            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        expr
    }

    fn parse_factor(&mut self) -> Expr {
        let mut expr = self.parse_unary();

        loop {
            self.skip_newlines();

            if !matches!(self.current(), Token::Star | Token::Slash) {
                break;
            }

            let op = match self.current() {
                Token::Star => "*",
                Token::Slash => "/",
                _ => unreachable!(),
            }
            .to_string();

            self.advance();
            let right = self.parse_unary();

            expr = Expr::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }

        expr
    }

    fn parse_unary(&mut self) -> Expr {
        self.skip_newlines();

        if matches!(self.current(), Token::Minus) {
            self.advance();
            let right = self.parse_unary();
            return Expr::BinaryOp {
                left: Box::new(Expr::Number(0)),
                op: "-".to_string(),
                right: Box::new(right),
            };
        } else if matches!(self.current(), Token::Plus) {
            self.advance();
            return self.parse_unary();
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Expr {
        let mut expr = match self.current() {
            Token::Number(n) => {
                let v = *n;
                self.advance();
                Expr::Number(v)
            }
            Token::FloatLiteral(f) => {
                let v = *f;
                self.advance();
                Expr::FloatLiteral(v)
            }
            Token::BoolLiteral(b) => {
                let v = *b;
                self.advance();
                Expr::BoolLiteral(v)
            }
            Token::KeywordCall => {
                self.advance();
                let fname = match self.current() {
                    Token::Identifier(n) => {
                        let id = n.clone();
                        self.advance();
                        id
                    }
                    _ => panic!("Expected function name after 'call'"),
                };
                if matches!(self.current(), Token::LeftParen) {
                    self.advance();
                    if !matches!(self.current(), Token::RightParen) {
                        panic!("Functions currently do not take arguments; remove them");
                    }
                    self.expect(Token::RightParen, "Expected ')' after function call");
                }
                Expr::FunctionCall(fname)
            }
            Token::KeywordMergeConflict => {
                self.advance();
                self.expect(Token::LeftParen, "Expected '(' after mergeConflict");
                let left = self.parse_expression();
                self.expect(Token::Comma, "Expected ',' between mergeConflict args");
                let right = self.parse_expression();
                self.expect(Token::RightParen, "Expected ')' after mergeConflict args");
                Expr::MergeConflict {
                    left: Box::new(left),
                    right: Box::new(right),
                    mode: None,
                }
            }
            Token::KeywordAss => {
                self.advance();
                self.expect(Token::LeftBracket, "Expected '[' after ASS");
                let expr = match self.current() {
                    Token::KeywordArarary => {
                        self.advance();
                        self.expect(Token::RightBracket, "Expected ']' after ARARARY");
                        Expr::ArrayLiteral
                    }
                    Token::KeywordBubble => {
                        self.advance();
                        self.expect(Token::RightBracket, "Expected ']' after BUBBLE");
                        Expr::StructLiteral {
                            name: "BUBBLE".to_string(),
                            args: Vec::new(),
                        }
                    }
                    Token::Identifier(name) => {
                        let id = name.clone();
                        self.advance();
                        self.expect(Token::RightBracket, "Expected ']' after struct name");
                        let mut args = Vec::new();
                        if matches!(self.current(), Token::LeftParen) {
                            self.advance();
                            if !matches!(self.current(), Token::RightParen) {
                                loop {
                                    let arg = self.parse_expression();
                                    args.push(arg);
                                    if matches!(self.current(), Token::RightParen) {
                                        break;
                                    }
                                    self.expect(Token::Comma, "Expected ',' between args");
                                }
                            }
                            self.expect(Token::RightParen, "Expected ')' after struct args");
                        }
                        Expr::StructLiteral { name: id, args }
                    }
                    _ => panic!("Expected ARARARY or struct name after ASS["),
                };
                expr
            }
            Token::StringLiteral(s) => {
                let txt = s.clone();
                self.advance();
                Expr::StringLiteral(txt)
            }
            Token::Identifier(name) => {
                let id = name.clone();

                if id == "SOURCE.REGISTER.LOAD" && matches!(self.peek_next(), Token::LeftParen) {
                    self.advance();
                    self.advance();
                    let reg_expr = self.parse_expression();
                    self.expect(Token::RightParen, "Expected ')' after register name");
                    return Expr::RegisterLoad(match reg_expr {
                        Expr::StringLiteral(s) => s,
                        _ => panic!("Register name must be a string literal"),
                    });
                }
                self.advance();
                if matches!(self.current(), Token::LeftParen) {
                    self.advance();
                    if !matches!(self.current(), Token::RightParen) {
                        panic!("Functions currently do not take arguments; remove them");
                    }
                    self.expect(Token::RightParen, "Expected ')' after function call");
                    Expr::FunctionCall(id)
                } else {
                    Expr::Identifier(id)
                }
            }
            Token::LeftParen => {
                self.advance();
                let expr = self.parse_expression();
                self.expect(Token::RightParen, "Expected ')'");
                expr
            }
            other => panic!("Unexpected token in expression: {:?}", other),
        };

        loop {
            self.skip_newlines();

            if matches!(self.current(), Token::LeftBracket) {
                self.advance();
                let idx = self.parse_expression();
                self.expect(Token::RightBracket, "Expected ']' after index");
                expr = Expr::Index {
                    target: Box::new(expr),
                    index: Box::new(idx),
                };
                continue;
            }

            if matches!(self.current(), Token::Dot)
                && matches!(self.peek_next(), Token::KeywordSwollow)
            {
                self.advance();
                self.advance();
                self.expect(Token::LeftParen, "Expected '(' after swollow");
                let fallback = self.parse_expression();
                self.expect(Token::RightParen, "Expected ')' after swollow fallback");
                expr = Expr::Swallow {
                    expr: Box::new(expr),
                    fallback: Box::new(fallback),
                };
                continue;
            } else if matches!(self.current(), Token::Dot)
                && matches!(self.peek_next(), Token::KeywordMerge)
            {
                self.advance();
                self.advance();
                self.expect(Token::LeftParen, "Expected '(' after merge");
                let mode_expr = self.parse_expression();
                self.expect(Token::RightParen, "Expected ')' after merge mode");

                match expr {
                    Expr::MergeConflict {
                        left,
                        right,
                        mode: None,
                    } => {
                        expr = Expr::MergeConflict {
                            left,
                            right,
                            mode: Some(Box::new(mode_expr)),
                        };
                    }
                    _ => panic!("merge() can only follow mergeConflict(...)"),
                }
                continue;
            } else if matches!(self.current(), Token::Dot) {
                self.advance();
                let name = match self.current() {
                    Token::Identifier(n) => {
                        let id = n.clone();
                        self.advance();
                        id
                    }
                    _ => panic!("Expected name after '.'"),
                };

                if matches!(self.current(), Token::LeftParen) {
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.current(), Token::RightParen) {
                        loop {
                            let arg = self.parse_expression();
                            args.push(arg);
                            if matches!(self.current(), Token::RightParen) {
                                break;
                            }
                            self.expect(Token::Comma, "Expected ',' between arguments");
                        }
                    }
                    self.expect(Token::RightParen, "Expected ')' after method args");

                    expr = Expr::MethodCall {
                        target: Box::new(expr),
                        name,
                        args,
                    };
                } else {
                    expr = Expr::Property {
                        target: Box::new(expr),
                        name,
                    };
                }
                continue;
            }
            break;
        }

        expr
    }
}
