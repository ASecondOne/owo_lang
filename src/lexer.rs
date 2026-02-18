use crate::token::Token;

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            chars: input.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).cloned()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek();
        self.pos += 1;
        ch
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();

        while let Some(c) = self.peek() {
            match c {
                ' ' | '\t' => {
                    self.advance();
                }

                '\r' => {
                    self.advance();
                }

                '\n' => {
                    self.advance();
                    tokens.push(Token::NewLine);
                }

                '"' => {
                    self.advance();
                    let mut s = String::new();
                    while let Some(ch) = self.advance() {
                        if ch == '"' {
                            break;
                        }
                        s.push(ch);
                    }
                    tokens.push(Token::StringLiteral(s));
                }

                c if c.is_ascii_digit() => {
                    let mut num = String::new();
                    while let Some(ch) = self.peek() {
                        if ch.is_ascii_digit() {
                            num.push(ch);
                            self.advance();
                        } else {
                            break;
                        }
                    }

                    let mut is_float = false;
                    if self.peek() == Some('.') {
                        if let Some(next) = self.chars.get(self.pos + 1) {
                            if next.is_ascii_digit() {
                                is_float = true;
                                num.push('.');
                                self.advance();
                                while let Some(ch) = self.peek() {
                                    if ch.is_ascii_digit() {
                                        num.push(ch);
                                        self.advance();
                                    } else {
                                        break;
                                    }
                                }
                            }
                        }
                    }

                    if is_float {
                        tokens.push(Token::FloatLiteral(num.parse().unwrap()));
                    } else {
                        tokens.push(Token::Number(num.parse().unwrap()));
                    }
                }

                '>' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::GreaterEqual);
                    } else {
                        tokens.push(Token::GreaterThan);
                    }
                }

                '<' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::LessEqual);
                    } else {
                        tokens.push(Token::LessThan);
                    }
                }

                '=' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::EqualEqual);
                    } else {
                        panic!("Single '=' not allowed, use '=='");
                    }
                }

                '!' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token::NotEqual);
                    } else {
                        panic!("Expected '!='");
                    }
                }

                '(' => {
                    self.advance();
                    tokens.push(Token::LeftParen);
                }

                ')' => {
                    self.advance();
                    tokens.push(Token::RightParen);
                }
                ',' => {
                    self.advance();
                    tokens.push(Token::Comma);
                }
                '.' => {
                    self.advance();
                    tokens.push(Token::Dot);
                }
                '[' => {
                    self.advance();
                    tokens.push(Token::LeftBracket);
                }
                ']' => {
                    self.advance();
                    tokens.push(Token::RightBracket);
                }

                '{' => {
                    self.advance();
                    tokens.push(Token::LeftBrace);
                }
                '}' => {
                    self.advance();
                    tokens.push(Token::RightBrace);
                }

                '+' => {
                    self.advance();
                    tokens.push(Token::Plus);
                }
                '-' => {
                    self.advance();
                    if self.peek() == Some('>') {
                        self.advance();
                        tokens.push(Token::Arrow);
                    } else {
                        tokens.push(Token::Minus);
                    }
                }
                '*' => {
                    self.advance();
                    tokens.push(Token::Star);
                }
                '/' => {
                    self.advance();
                    tokens.push(Token::Slash);
                }

                '$' => {
                    self.advance();
                    tokens.push(Token::Assign);
                }

                _ => {
                    let mut ident = String::new();
                    let remaining: String = self.chars.iter().skip(self.pos).collect();
                    if remaining.starts_with("SOURCE.REGISTER.LOAD") {
                        ident.push_str("SOURCE.REGISTER.LOAD");
                        for _ in 0.."SOURCE.REGISTER.LOAD".len() {
                            self.advance();
                        }
                    } else if remaining.starts_with("SOURCE.REGISTER.REG") {
                        ident.push_str("SOURCE.REGISTER.REG");
                        for _ in 0.."SOURCE.REGISTER.REG".len() {
                            self.advance();
                        }
                    } else {
                        while let Some(ch) = self.peek() {
                            if ch.is_alphanumeric() || ch == '_' || ch == '?' {
                                ident.push(ch);
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }

                    if ident.is_empty() {
                        let bad = self.peek().unwrap_or('\0');
                        panic!(
                            "Unexpected character `{}` at byte-like position {}",
                            bad, self.pos
                        );
                    }

                    match ident.as_str() {
                        "fortnight" => tokens.push(Token::KeywordFortnight),
                        "pub" => tokens.push(Token::KeywordPub),
                        "notPub" => tokens.push(Token::KeywordNotPub),
                        "let" => tokens.push(Token::KeywordLet),
                        "day" => tokens.push(Token::KeywordDay),
                        "midday" => tokens.push(Token::KeywordMidday),
                        "night" => tokens.push(Token::KeywordNight),
                        "midnight" => tokens.push(Token::KeywordMidnight),
                        "MASTER" => tokens.push(Token::KeywordMaster),
                        "return" => tokens.push(Token::KeywordReturn),
                        "call" => tokens.push(Token::KeywordCall),
                        "mergeConflict" => tokens.push(Token::KeywordMergeConflict),
                        "merge" => tokens.push(Token::KeywordMerge),
                        "swollow" => tokens.push(Token::KeywordSwollow),
                        "sollow" => tokens.push(Token::KeywordSwollow),
                        "loop" => tokens.push(Token::KeywordLoop),
                        "forgor" => tokens.push(Token::KeywordForgor),
                        "ASS" => tokens.push(Token::KeywordAss),
                        "ARARARY" => tokens.push(Token::KeywordArarary),
                        "BUBBLE" => tokens.push(Token::KeywordBubble),
                        "lonely" => tokens.push(Token::KeywordLonely),
                        "GimmeThat" => tokens.push(Token::KeywordGimmeThat),
                        "struct" => tokens.push(Token::KeywordStruct),
                        "ForEvery" => tokens.push(Token::KeywordForEvery),
                        "IN" => tokens.push(Token::KeywordIn),
                        "daloop" => tokens.push(Token::KeywordDaLoop),
                        "Simelar" => tokens.push(Token::KeywordSimelar),
                        "lascht" => tokens.push(Token::KeywordLascht),
                        "iAmOut" => tokens.push(Token::KeywordIAmOut),
                        "NahNextOne" => tokens.push(Token::KeywordNahNextOne),
                        "IfThis" => tokens.push(Token::KeywordIf),
                        "ThenThat" => tokens.push(Token::KeywordThen),
                        "nevermind" => tokens.push(Token::KeywordNevermind),
                        "print" => tokens.push(Token::KeywordPrint),
                        "soutn" => tokens.push(Token::KeywordPrint),
                        "true" => tokens.push(Token::BoolLiteral(true)),
                        "false" => tokens.push(Token::BoolLiteral(false)),
                        "varav" => tokens.push(Token::VarDef),
                        "varvar" => tokens.push(Token::VarDef),
                        "NUMNUM" => tokens.push(Token::TypeInt),
                        "LOTSOFCHARS" => tokens.push(Token::TypeString),
                        "FLOWTING" => tokens.push(Token::TypeFloat),
                        "SMOL" => tokens.push(Token::TypeByte),
                        "BOOL" => tokens.push(Token::TypeBool),
                        "NULL" => tokens.push(Token::TypeNull),

                        "fuckAround" => tokens.push(Token::KeywordFuckAround),
                        "findOut" => tokens.push(Token::KeywordFindOut),

                        _ => {
                            tokens.push(Token::Identifier(ident));
                        }
                    }
                }
            }
        }

        tokens.push(Token::Eof);
        tokens
    }
}
