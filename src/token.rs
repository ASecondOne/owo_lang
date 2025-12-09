#[derive(Debug, Clone)]
pub enum Token {
    // basic
    Eof,
    NewLine,

    // literals & identifiers
    Number(i64),
    StringLiteral(String),
    Identifier(String),

    // punctuation
    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    Dot,
    Comma,
    LeftBracket,
    RightBracket,

    // operators
    Plus,
    Minus,
    Star,
    Slash,
    GreaterThan,
    LessThan,
    GreaterEqual,
    LessEqual,
    EqualEqual,
    NotEqual,
    Assign, // your '$' mapped here
    Arrow,  // '->'

    // keywords
    KeywordFortnight,     // fortnight
    KeywordPub,           // pub
    KeywordNotPub,        // notPub
    KeywordLet,           // let
    KeywordDay,           // day
    KeywordMidday,        // midday
    KeywordNight,         // night
    KeywordMidnight,      // midnight
    KeywordMaster,        // MASTER
    KeywordReturn,        // return
    KeywordCall,          // call
    KeywordSwollow,       // swollow
    KeywordMergeConflict, // mergeConflict
    KeywordMerge,         // merge
    KeywordForgor,        // forgor (for-loop)
    KeywordAss,           // ASS
    KeywordArarary,       // ARARARY
    KeywordBubble,        // BUBBLE
    KeywordLonely,        // lonely
    KeywordGimmeThat,     // GimmeThat
    KeywordStruct,        // struct
    KeywordLoop,          // loop
    KeywordDaLoop,        // daloop
    KeywordForEvery,      // ForEvery
    KeywordIn,            // IN
    KeywordIf,            // IfThis
    KeywordThen,          // ThenThat
    KeywordNevermind,     // nevermind
    KeywordPrint,         // print
    KeywordSimelar,       // Simelar (switch)
    KeywordLascht,        // lascht (default)
    KeywordIAmOut,        // iAmOut (break)
    KeywordNahNextOne,    // NahNextOne (continue)

    VarDef,     // varav
    TypeInt,    // NUMNUM
    TypeString, // LOTSOFCHARS
    TypeFloat,  // FLOWTING
    TypeByte,   // SMOL
    TypeBool,   // BOOL
    TypeNull,   // NULL

    BoolLiteral(bool), // true / false

    // NEW:
    KeywordFuckAround, // fuckAround
    KeywordFindOut,    // findOut
}
