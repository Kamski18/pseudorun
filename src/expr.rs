//! The pseudocode expression language and statement-header parsers.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Num(f64),
    Text(String),
    Bool(bool),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Num(_) => "Number",
            Value::Text(_) => "String",
            Value::Bool(_) => "Boolean",
        }
    }

    pub fn display(&self) -> String {
        match self {
            Value::Num(n) => fmt_num(*n),
            Value::Text(s) => s.clone(),
            Value::Bool(b) => if *b { "True" } else { "False" }.to_string(),
        }
    }

    pub fn num(&self) -> Result<f64, String> {
        match self {
            Value::Num(n) => Ok(*n),
            other => Err(format!("expected a Number, got a {}", other.type_name())),
        }
    }

    pub fn text(&self) -> Result<String, String> {
        match self {
            Value::Text(s) => Ok(s.clone()),
            other => Err(format!("expected a String, got a {}", other.type_name())),
        }
    }

    pub fn boolean(&self) -> Result<bool, String> {
        match self {
            Value::Bool(b) => Ok(*b),
            other => Err(format!("expected a Boolean, got a {}", other.type_name())),
        }
    }
}

fn fmt_num(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{}", n as i64);
    }
    let s = format!("{n:.10}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Lit(Value),
    Var(String),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    And,
    Or,
    Not,
    True,
    False,
    Op(char),
    Cmp(Cmp),
    LParen,
    RParen,
    Comma,
    Semi,
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let mut out = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i < chars.len() && chars[i] == '.' {
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let text: String = chars[start..i].iter().collect();
            let n = text
                .parse::<f64>()
                .map_err(|_| format!("invalid number `{text}`"))?;
            out.push(Tok::Num(n));
            continue;
        }
        if c == '"' || c == '\'' {
            let quote = c;
            i += 1;
            let mut s = String::new();
            let mut closed = false;
            while i < chars.len() {
                let ch = chars[i];
                if ch == quote {
                    closed = true;
                    i += 1;
                    break;
                }
                // shortcut: Word's curly quote at the end of a line closes a single-quoted string
                if quote == '\''
                    && (ch == '\u{2019}' || ch == '\u{2018}')
                    && chars[i + 1..]
                        .iter()
                        .take_while(|n| **n != '\n')
                        .all(|n| n.is_whitespace())
                {
                    closed = true;
                    i += 1;
                    break;
                }
                if ch == '\n' {
                    break;
                }
                s.push(ch);
                i += 1;
            }
            if !closed && quote == '"' {
                return Err("unterminated string literal".to_string());
            }
            out.push(Tok::Str(s));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            out.push(match word.to_ascii_lowercase().as_str() {
                "and" => Tok::And,
                "or" => Tok::Or,
                "not" => Tok::Not,
                "true" => Tok::True,
                "false" => Tok::False,
                _ => Tok::Ident(word),
            });
            continue;
        }
        match c {
            '+' | '-' | '*' | '/' | '%' | '^' => {
                out.push(Tok::Op(c));
                i += 1;
            }
            '&' => {
                if chars.get(i + 1) == Some(&'&') {
                    out.push(Tok::And);
                    i += 2;
                } else {
                    out.push(Tok::Op('&'));
                    i += 1;
                }
            }
            '|' => {
                if chars.get(i + 1) == Some(&'|') {
                    out.push(Tok::Or);
                    i += 2;
                } else {
                    return Err("unexpected character `|`".to_string());
                }
            }
            ';' => {
                out.push(Tok::Semi);
                i += 1;
            }
            '=' => {
                if chars.get(i + 1) == Some(&'=') {
                    i += 1;
                }
                out.push(Tok::Cmp(Cmp::Eq));
                i += 1;
            }
            '<' => {
                let next = chars.get(i + 1).copied();
                let cmp = match next {
                    Some('>') => {
                        i += 1;
                        Cmp::Ne
                    }
                    Some('=') => {
                        i += 1;
                        Cmp::Le
                    }
                    _ => Cmp::Lt,
                };
                out.push(Tok::Cmp(cmp));
                i += 1;
            }
            '>' => {
                let next = chars.get(i + 1).copied();
                let cmp = match next {
                    Some('=') => {
                        i += 1;
                        Cmp::Ge
                    }
                    _ => Cmp::Gt,
                };
                out.push(Tok::Cmp(cmp));
                i += 1;
            }
            '!' => {
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    out.push(Tok::Cmp(Cmp::Ne));
                    i += 2;
                } else {
                    return Err("unexpected character `!`".to_string());
                }
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            other => return Err(format!("unexpected character `{other}`")),
        }
    }
    Ok(out)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn eat(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn expr(mut self) -> Result<Expr, String> {
        let e = self.or()?;
        if self.pos < self.toks.len() {
            return Err("unexpected text after the expression".to_string());
        }
        Ok(e)
    }

    fn or(&mut self) -> Result<Expr, String> {
        let mut lhs = self.and()?;
        while matches!(self.peek(), Some(Tok::Or)) {
            self.eat();
            let rhs = self.and()?;
            lhs = Expr::Bin(BinOp::Or, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn and(&mut self) -> Result<Expr, String> {
        let mut lhs = self.not()?;
        while matches!(self.peek(), Some(Tok::And)) {
            self.eat();
            let rhs = self.not()?;
            lhs = Expr::Bin(BinOp::And, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn not(&mut self) -> Result<Expr, String> {
        if matches!(self.peek(), Some(Tok::Not)) {
            self.eat();
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let mut lhs = self.concat()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Cmp(Cmp::Eq)) => BinOp::Eq,
                Some(Tok::Cmp(Cmp::Ne)) => BinOp::Ne,
                Some(Tok::Cmp(Cmp::Lt)) => BinOp::Lt,
                Some(Tok::Cmp(Cmp::Le)) => BinOp::Le,
                Some(Tok::Cmp(Cmp::Gt)) => BinOp::Gt,
                Some(Tok::Cmp(Cmp::Ge)) => BinOp::Ge,
                _ => break,
            };
            self.eat();
            let rhs = self.concat()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn concat(&mut self) -> Result<Expr, String> {
        let mut lhs = self.additive()?;
        while matches!(self.peek(), Some(Tok::Op('&'))) {
            self.eat();
            let rhs = self.additive()?;
            lhs = Expr::Bin(BinOp::Concat, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn additive(&mut self) -> Result<Expr, String> {
        let mut lhs = self.multiplicative()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op('+')) => BinOp::Add,
                Some(Tok::Op('-')) => BinOp::Sub,
                _ => break,
            };
            self.eat();
            let rhs = self.multiplicative()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn multiplicative(&mut self) -> Result<Expr, String> {
        let mut lhs = self.unary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Op('*')) => BinOp::Mul,
                Some(Tok::Op('/')) => BinOp::Div,
                Some(Tok::Op('%')) => BinOp::Mod,
                _ => break,
            };
            self.eat();
            let rhs = self.unary()?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if matches!(self.peek(), Some(Tok::Op('-'))) {
            self.eat();
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        if matches!(self.peek(), Some(Tok::Op('+'))) {
            self.eat();
            return self.unary();
        }
        self.power()
    }

    fn power(&mut self) -> Result<Expr, String> {
        let lhs = self.primary()?;
        if matches!(self.peek(), Some(Tok::Op('^'))) {
            self.eat();
            let rhs = self.unary()?;
            return Ok(Expr::Bin(BinOp::Pow, Box::new(lhs), Box::new(rhs)));
        }
        Ok(lhs)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.eat() {
            Some(Tok::Num(n)) => Ok(Expr::Lit(Value::Num(n))),
            Some(Tok::Str(s)) => Ok(Expr::Lit(Value::Text(s))),
            Some(Tok::True) => Ok(Expr::Lit(Value::Bool(true))),
            Some(Tok::False) => Ok(Expr::Lit(Value::Bool(false))),
            Some(Tok::Ident(name)) => {
                if matches!(self.peek(), Some(Tok::LParen)) {
                    self.eat();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Tok::RParen)) {
                        loop {
                            args.push(self.or()?);
                            if matches!(self.peek(), Some(Tok::Comma)) {
                                self.eat();
                                continue;
                            }
                            break;
                        }
                    }
                    if !matches!(self.eat(), Some(Tok::RParen)) {
                        return Err("missing `)`".to_string());
                    }
                    Ok(Expr::Call(name, args))
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Tok::LParen) => {
                let e = self.or()?;
                if !matches!(self.eat(), Some(Tok::RParen)) {
                    return Err("missing `)`".to_string());
                }
                Ok(e)
            }
            Some(t) => Err(format!("unexpected token {t:?}")),
            None => Err("expected a value".to_string()),
        }
    }
}

pub fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    name.chars().all(|c| c.is_alphanumeric() || c == '_')
}

pub fn parse(src: &str) -> Result<Expr, String> {
    if src.trim().is_empty() {
        return Err("expression is empty".to_string());
    }
    let toks = lex(src)?;
    Parser { toks, pos: 0 }.expr()
}

fn parse_slice(toks: &[Tok]) -> Result<Expr, String> {
    if toks.is_empty() {
        return Err("expression is empty".to_string());
    }
    Parser {
        toks: toks.to_vec(),
        pos: 0,
    }
    .expr()
}

pub fn eval(expr: &Expr, vars: &BTreeMap<String, Value>) -> Result<Value, String> {
    match expr {
        Expr::Lit(v) => Ok(v.clone()),
        Expr::Var(name) => vars
            .get(name)
            .or_else(|| {
                vars.iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(name))
                    .map(|(_, v)| v)
            })
            .cloned()
            .ok_or_else(|| format!("variable `{name}` is not defined")),
        Expr::Neg(e) => Ok(Value::Num(-eval(e, vars)?.num()?)),
        Expr::Not(e) => Ok(Value::Bool(!eval(e, vars)?.boolean()?)),
        Expr::Call(name, args) => eval_call(name, args, vars),
        Expr::Bin(op, a, b) => match op {
            BinOp::And => {
                let lhs = eval(a, vars)?.boolean()?;
                if !lhs {
                    return Ok(Value::Bool(false));
                }
                Ok(Value::Bool(eval(b, vars)?.boolean()?))
            }
            BinOp::Or => {
                let lhs = eval(a, vars)?.boolean()?;
                if lhs {
                    return Ok(Value::Bool(true));
                }
                Ok(Value::Bool(eval(b, vars)?.boolean()?))
            }
            BinOp::Concat => Ok(Value::Text(format!(
                "{}{}",
                eval(a, vars)?.display(),
                eval(b, vars)?.display()
            ))),
            _ => {
                let lhs = eval(a, vars)?;
                let rhs = eval(b, vars)?;
                binary(*op, lhs, rhs)
            }
        },
    }
}

fn binary(op: BinOp, lhs: Value, rhs: Value) -> Result<Value, String> {
    use BinOp::*;
    if matches!(op, Eq | Ne) {
        let eq = match (&lhs, &rhs) {
            (Value::Num(a), Value::Num(b)) => a == b,
            (Value::Text(a), Value::Text(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            _ => {
                return Err(format!(
                    "cannot compare a {} with a {}",
                    lhs.type_name(),
                    rhs.type_name()
                ));
            }
        };
        return Ok(Value::Bool(if op == Eq { eq } else { !eq }));
    }
    // Syllabus style: "Day " + days joins text; numbers still add normally.
    if op == Add && (matches!(lhs, Value::Text(_)) || matches!(rhs, Value::Text(_))) {
        return Ok(Value::Text(format!("{}{}", lhs.display(), rhs.display())));
    }
    if matches!(op, Lt | Le | Gt | Ge) {
        let ord = match (&lhs, &rhs) {
            (Value::Num(a), Value::Num(b)) => a.partial_cmp(b),
            (Value::Text(a), Value::Text(b)) => Some(a.cmp(b)),
            _ => {
                return Err(format!(
                    "cannot order a {} against a {}",
                    lhs.type_name(),
                    rhs.type_name()
                ));
            }
        };
        let ordering = ord.ok_or("cannot compare these values")?;
        let yes = match op {
            Lt => ordering.is_lt(),
            Le => ordering.is_le(),
            Gt => ordering.is_gt(),
            Ge => ordering.is_ge(),
            _ => unreachable!(),
        };
        return Ok(Value::Bool(yes));
    }
    let a = lhs.num().map_err(|e| format!("{e} in this arithmetic"))?;
    let b = rhs.num().map_err(|e| format!("{e} in this arithmetic"))?;
    Ok(Value::Num(match op {
        Add => a + b,
        Sub => a - b,
        Mul => a * b,
        Div => {
            if b == 0.0 {
                return Err("division by zero".to_string());
            }
            a / b
        }
        Mod => {
            if b == 0.0 {
                return Err("modulo by zero".to_string());
            }
            a % b
        }
        Pow => a.powf(b),
        _ => unreachable!(),
    }))
}

fn eval_call(name: &str, args: &[Expr], vars: &BTreeMap<String, Value>) -> Result<Value, String> {
    let mut vals = Vec::with_capacity(args.len());
    for a in args {
        vals.push(eval(a, vars)?);
    }
    let arity = |n: usize| -> Result<(), String> {
        if vals.len() == n {
            Ok(())
        } else {
            Err(format!("`{name}` expects {n} argument(s)"))
        }
    };
    match name.to_ascii_lowercase().as_str() {
        "abs" => {
            arity(1)?;
            Ok(Value::Num(vals[0].num()?.abs()))
        }
        "floor" => {
            arity(1)?;
            Ok(Value::Num(vals[0].num()?.floor()))
        }
        "ceil" => {
            arity(1)?;
            Ok(Value::Num(vals[0].num()?.ceil()))
        }
        "round" => {
            arity(1)?;
            Ok(Value::Num(vals[0].num()?.round()))
        }
        "sqrt" => {
            arity(1)?;
            let n = vals[0].num()?;
            if n < 0.0 {
                return Err("sqrt of a negative number".to_string());
            }
            Ok(Value::Num(n.sqrt()))
        }
        "min" => {
            arity(2)?;
            Ok(Value::Num(vals[0].num()?.min(vals[1].num()?)))
        }
        "max" => {
            arity(2)?;
            Ok(Value::Num(vals[0].num()?.max(vals[1].num()?)))
        }
        "len" => {
            arity(1)?;
            Ok(Value::Num(vals[0].text()?.chars().count() as f64))
        }
        _ => Err(format!("unknown function `{name}`")),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeclTy {
    Integer,
    Real,
    String,
    Boolean,
}

impl DeclTy {
    pub fn from_name(name: &str) -> Option<DeclTy> {
        match name.to_ascii_lowercase().as_str() {
            "integer" => Some(DeclTy::Integer),
            "real" | "number" | "float" | "double" => Some(DeclTy::Real),
            "string" => Some(DeclTy::String),
            "boolean" | "bool" => Some(DeclTy::Boolean),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DeclTy::Integer => "Integer",
            DeclTy::Real => "Real",
            DeclTy::String => "String",
            DeclTy::Boolean => "Boolean",
        }
    }

    pub fn default_value(self) -> Value {
        match self {
            DeclTy::Integer | DeclTy::Real => Value::Num(0.0),
            DeclTy::String => Value::Text(String::new()),
            DeclTy::Boolean => Value::Bool(false),
        }
    }

    pub fn coerce(self, v: Value) -> Result<Value, String> {
        match (self, v) {
            (DeclTy::Real, Value::Num(n)) => Ok(Value::Num(n)),
            (DeclTy::Integer, Value::Num(n)) => Ok(Value::Num(n.trunc())),
            (DeclTy::String, Value::Text(s)) => Ok(Value::Text(s)),
            (DeclTy::Boolean, Value::Bool(b)) => Ok(Value::Bool(b)),
            (ty, v) => Err(format!(
                "cannot store a {} in a {} variable",
                v.type_name(),
                ty.label()
            )),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Declaration {
    pub name: String,
    pub ty: Option<DeclTy>,
    pub value: Option<Expr>,
}

pub fn parse_declaration(src: &str) -> Result<Declaration, String> {
    let toks = lex(src)?;
    let mut i = 0;
    let mut ty = None;
    if let Some(Tok::Ident(word)) = toks.first() {
        ty = DeclTy::from_name(word);
        if ty.is_some() {
            i = 1;
        }
    }
    let name = match toks.get(i) {
        Some(Tok::Ident(n)) => n.clone(),
        _ => return Err("expected a variable name".to_string()),
    };
    i += 1;
    if i >= toks.len() {
        return Ok(Declaration {
            name,
            ty,
            value: None,
        });
    }
    if !matches!(toks.get(i), Some(Tok::Cmp(Cmp::Eq))) {
        return Err("expected `=` after the variable name".to_string());
    }
    i += 1;
    let value = parse_slice(&toks[i..])?;
    Ok(Declaration {
        name,
        ty,
        value: Some(value),
    })
}

pub fn parse_assignment(src: &str) -> Result<(String, Expr), String> {
    let toks = lex(src)?;
    let Some(Tok::Ident(name)) = toks.first() else {
        return Err("expected `name = value`".to_string());
    };
    if DeclTy::from_name(name).is_some() {
        return Err("use a Declare node for a typed declaration".to_string());
    }
    if !matches!(toks.get(1), Some(Tok::Cmp(Cmp::Eq))) {
        return Err("expected `=` after the variable name".to_string());
    }
    let expr = parse_slice(&toks[2..])?;
    Ok((name.clone(), expr))
}

#[derive(Clone, Debug)]
pub struct ForHeader {
    pub name: String,
    pub ty: Option<DeclTy>,
    pub start: Expr,
    pub end: Option<Expr>,
    pub step: Option<Expr>,
    /// Set for C-style headers like `FOR (i = 1; i <= n; i++)`.
    pub cond: Option<Expr>,
}

fn top_level_index(toks: &[Tok], from: usize, word: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate().skip(from) {
        match t {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            Tok::Ident(w) if depth == 0 && w.eq_ignore_ascii_case(word) => return Some(i),
            _ => {}
        }
    }
    None
}

pub fn parse_for(src: &str) -> Result<ForHeader, String> {
    let toks = lex(src)?;
    let mut i = 0;
    if matches!(toks.first(), Some(Tok::Ident(w)) if w.eq_ignore_ascii_case("for")) {
        i = 1;
    }

    let mut semis = Vec::new();
    let mut depth = 0i32;
    for (idx, t) in toks.iter().enumerate().skip(i) {
        match t {
            Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            Tok::Semi if depth == 0 => semis.push(idx),
            _ => {}
        }
    }
    if !semis.is_empty() {
        if semis.len() != 2 {
            return Err("expected `for (i = 1; i <= n; i++)`".to_string());
        }
        return parse_c_for(
            &toks[i..semis[0]],
            &toks[semis[0] + 1..semis[1]],
            &toks[semis[1] + 1..],
        );
    }

    let mut ty = None;
    if let Some(Tok::Ident(word)) = toks.get(i) {
        ty = DeclTy::from_name(word);
        if ty.is_some() {
            i += 1;
        }
    }
    let name = match toks.get(i) {
        Some(Tok::Ident(n)) => n.clone(),
        _ => return Err("expected a loop variable, e.g. i = 1 to 10".to_string()),
    };
    i += 1;
    if !matches!(toks.get(i), Some(Tok::Cmp(Cmp::Eq))) {
        return Err("expected `=` before the loop range".to_string());
    }
    i += 1;
    let to_idx =
        top_level_index(&toks, i, "to").ok_or("expected `to` in the loop header, e.g. 1 to 10")?;
    let start = parse_slice(&toks[i..to_idx])?;
    i = to_idx + 1;
    let step_idx = top_level_index(&toks, i, "step");
    let (end, step) = match step_idx {
        Some(s) => {
            // `1 TO n, Step 1` has a comma before Step.
            let end_end = if s > 0 && matches!(toks.get(s - 1), Some(Tok::Comma)) {
                s - 1
            } else {
                s
            };
            (
                parse_slice(&toks[i..end_end])?,
                Some(parse_slice(&toks[s + 1..])?),
            )
        }
        None => (parse_slice(&toks[i..])?, None),
    };
    Ok(ForHeader {
        name,
        ty,
        start,
        end: Some(end),
        step,
        cond: None,
    })
}

fn parse_c_for(init: &[Tok], cond: &[Tok], update: &[Tok]) -> Result<ForHeader, String> {
    let name = match init.first() {
        Some(Tok::Ident(n)) => n.clone(),
        _ => return Err("expected a loop variable, e.g. (i = 1; i <= n; i++)".to_string()),
    };
    if !matches!(init.get(1), Some(Tok::Cmp(Cmp::Eq))) {
        return Err("expected `=` after the loop variable".to_string());
    }
    let start = parse_slice(&init[2..])?;
    let cond = parse_slice(cond)?;
    // shortcut: only name++ / name-- updates; add += when a syllabus loop needs it
    let step = match update {
        [Tok::Ident(w), Tok::Op('+'), Tok::Op('+')] if w.eq_ignore_ascii_case(&name) => 1.0,
        [Tok::Ident(w), Tok::Op('-'), Tok::Op('-')] if w.eq_ignore_ascii_case(&name) => -1.0,
        _ => return Err(format!("expected `{name}++` or `{name}--` to end the loop header")),
    };
    Ok(ForHeader {
        name,
        ty: None,
        start,
        end: None,
        step: Some(Expr::Lit(Value::Num(step))),
        cond: Some(cond),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> BTreeMap<String, Value> {
        let mut v = BTreeMap::new();
        v.insert("x".to_string(), Value::Num(4.0));
        v.insert("name".to_string(), Value::Text("Ada".to_string()));
        v.insert("ok".to_string(), Value::Bool(true));
        v
    }

    fn run(src: &str) -> Value {
        eval(&parse(src).unwrap(), &vars()).unwrap()
    }

    #[test]
    fn precedence_and_parens() {
        assert_eq!(run("2 + 3 * 4"), Value::Num(14.0));
        assert_eq!(run("(2 + 3) * 4"), Value::Num(20.0));
        assert_eq!(run("-2 ^ 2"), Value::Num(-4.0));
        assert_eq!(run("2 ^ 3 ^ 2"), Value::Num(512.0));
        assert_eq!(run("10 % 4"), Value::Num(2.0));
    }

    #[test]
    fn variables_and_strings() {
        assert_eq!(run("x * 2"), Value::Num(8.0));
        assert_eq!(run("\"Hi, \" & name"), Value::Text("Hi, Ada".to_string()));
        assert_eq!(run("len(name)"), Value::Num(3.0));
        assert_eq!(run("min(x, 2)"), Value::Num(2.0));
    }

    #[test]
    fn comparisons_and_booleans() {
        assert_eq!(run("x > 3 and not false"), Value::Bool(true));
        assert_eq!(run("x = 4"), Value::Bool(true));
        assert_eq!(run("x == 4"), Value::Bool(true));
        assert_eq!(run("x <> 4"), Value::Bool(false));
        assert_eq!(run("'Yes' == 'Yes'"), Value::Bool(true));
        assert_eq!(run("x != 4"), Value::Bool(false));
        assert_eq!(run("x >= 4 or ok = false"), Value::Bool(true));
    }

    #[test]
    fn errors_are_plain_language() {
        assert!(parse("1 +").is_err());
        assert!(eval(&parse("x - name").unwrap(), &vars()).is_err());
        assert!(eval(&parse("1 / 0").unwrap(), &vars()).is_err());
        assert!(eval(&parse("sqrt(-1)").unwrap(), &vars()).is_err());
    }

    #[test]
    fn declarations() {
        let d = parse_declaration("Integer count = 0").unwrap();
        assert_eq!(d.name, "count");
        assert_eq!(d.ty, Some(DeclTy::Integer));
        assert!(d.value.is_some());

        let d = parse_declaration("name").unwrap();
        assert_eq!(d.name, "name");
        assert!(d.ty.is_none() && d.value.is_none());

        assert!(parse_declaration("Integer = 3").is_err());
        assert!(parse_declaration("count 3").is_err());
    }

    #[test]
    fn assignments() {
        let (name, expr) = parse_assignment("total = total + 1").unwrap();
        assert_eq!(name, "total");
        assert!(matches!(expr, Expr::Bin(BinOp::Add, _, _)));
        assert!(parse_assignment("Integer x = 1").is_err());
        assert!(parse_assignment("x + 1").is_err());
    }

    #[test]
    fn for_headers() {
        let f = parse_for("Integer i = 1 to 10").unwrap();
        assert_eq!(f.name, "i");
        assert_eq!(f.ty, Some(DeclTy::Integer));
        assert!(f.step.is_none());

        let f = parse_for("For i = 10 to 1 step -2").unwrap();
        assert!(f.ty.is_none());
        assert!(f.step.is_some());

        let f = parse_for("i = 1 to max").unwrap();
        assert!(matches!(f.end, Some(Expr::Var(ref n)) if n == "max"));
        assert!(parse_for("i = 1").is_err());
    }

    #[test]
    fn syllabus_for_headers() {
        let f = parse_for("i = 1 TO n, Step 1").unwrap();
        assert_eq!(f.name, "i");
        assert!(matches!(f.end, Some(Expr::Var(ref n)) if n == "n"));
        assert!(matches!(f.step, Some(Expr::Lit(Value::Num(s))) if s == 1.0));
        assert!(f.cond.is_none());

        let f = parse_for("days = 1; days <= totalDay; days++").unwrap();
        assert_eq!(f.name, "days");
        assert!(f.cond.is_some());
        assert!(matches!(f.step, Some(Expr::Lit(Value::Num(s))) if s == 1.0));

        let f = parse_for("i = 10; i >= 1; i--").unwrap();
        assert!(matches!(f.step, Some(Expr::Lit(Value::Num(s))) if s == -1.0));

        assert!(parse_for("i = 1; i <= 4; i + 2").is_err());
    }

    #[test]
    fn syllabus_operators_and_text_join() {
        assert_eq!(run("4 > 1 && 2 < 3"), Value::Bool(true));
        assert_eq!(run("false || ok"), Value::Bool(true));
        assert_eq!(
            run("\"Day \" + 3 + \" - meals\""),
            Value::Text("Day 3 - meals".to_string())
        );
        assert_eq!(run("1 + 2"), Value::Num(3.0));
    }
}
