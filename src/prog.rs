//! Parses Flowgorithm-style pseudocode into a flat instruction list.

use crate::expr::{self, BinOp, DeclTy, Expr, Value};

#[derive(Clone, Debug)]
pub struct Problem {
    pub line: usize,
    pub message: String,
}

impl Problem {
    pub fn hint(&self) -> Option<&'static str> {
        hint_for(&self.message)
    }
}

/// One plain sentence on how to fix a message, shown under it in the inspector.
/// Matching on our own wording keeps this in one place instead of a field on every error.
pub fn hint_for(message: &str) -> Option<&'static str> {
    let m = message.to_ascii_lowercase();
    Some(if m.contains("don't understand this line") {
        "Check the first word for a typo. A line starts with START, DECLARE, SET, DISPLAY, PROMPT, READ, IF, WHILE, FOR, or `name = value`."
    } else if m.contains("missing its") {
        "Every block that opens needs a closing line: Start ends with End, If with EndIf, While with EndWhile, For with EndFor."
    } else if m.contains("without a matching") {
        "This closing line has no opening block above it. Remove it, or add the If / While / For it belongs to."
    } else if m.contains("needs a condition") {
        "Write the test after the keyword, e.g. If total > 100."
    } else if m.contains("needs a variable") {
        "Name the variable that should receive the typed value, e.g. Read name."
    } else if m.contains("needs at least one variable name") {
        "List one or more names after Declare, e.g. Declare total, price."
    } else if m.contains("needs something to print") {
        "Put a value or some text after Display, e.g. Display \"Total:\", total."
    } else if m.contains("not a valid variable name") {
        "Use letters, digits or _ and start with a letter, e.g. totalPrice."
    } else if m.contains("is already declared") {
        "Declare each name once; afterwards assign with `name = value`."
    } else if m.contains("division by zero") {
        "The bottom of the division worked out to 0. Check that value before dividing."
    } else if m.contains("not defined") {
        "Declare the variable before using it, and check the spelling. Names ignore case but must exist."
    } else if m.contains("must be boolean") {
        "Use a comparison in the condition, e.g. count >= 3, not just a number."
    } else if m.contains("step cannot be zero") {
        "Give the For loop a non-zero Step so it can move, e.g. Step 1 or Step -1."
    } else if m.contains("not a whole number") {
        "An Integer only takes whole numbers, like 5 or -3."
    } else if m.contains("is not a number") {
        "A Real takes a number, like 9.99."
    } else if m.contains("is not true or false") {
        "A Boolean input takes True or False."
    } else {
        return None;
    })
}

fn problem(line: usize, message: impl Into<String>) -> Problem {
    Problem {
        line,
        message: message.into(),
    }
}

#[derive(Clone, Debug)]
pub struct Program {
    pub code: Vec<Instr>,
}

#[derive(Clone, Debug)]
pub struct Instr {
    pub op: Op,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum Op {
    Declare {
        name: String,
        ty: Option<DeclTy>,
        init: Option<Expr>,
    },
    Assign {
        name: String,
        expr: Expr,
    },
    Output {
        expr: Expr,
    },
    Input {
        name: String,
        prompt: Option<Expr>,
    },
    JumpIfFalse {
        cond: Expr,
        target: usize,
    },
    Jump {
        target: usize,
    },
    ForInit {
        name: String,
        ty: Option<DeclTy>,
        start: Expr,
    },
    ForCheck {
        name: String,
        end: Expr,
        step: Expr,
        cond: Option<Expr>,
        target: usize,
    },
    ForNext {
        name: String,
        step: Expr,
        target: usize,
    },
    Halt,
}

#[derive(Clone, Debug)]
struct Stmt {
    line: usize,
    kind: StmtKind,
}

#[derive(Clone, Debug)]
enum StmtKind {
    Declare {
        name: String,
        ty: Option<DeclTy>,
        init: Option<Expr>,
    },
    Assign {
        name: String,
        expr: Expr,
    },
    Output {
        expr: Expr,
    },
    Input {
        name: String,
        prompt: Option<Expr>,
    },
    If {
        branches: Vec<(Expr, Vec<Stmt>, usize)>,
        else_body: Vec<Stmt>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    For {
        name: String,
        ty: Option<DeclTy>,
        start: Expr,
        end: Expr,
        step: Expr,
        cond: Option<Expr>,
        body: Vec<Stmt>,
    },
}

#[derive(Clone, Debug)]
struct Line {
    number: usize,
    text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EndKind {
    EndIf,
    Else,
    ElseIf,
    EndWhile,
    EndFor,
}

enum BlockEnd {
    EndIf,
    Else,
    ElseIf(Expr, usize),
    EndWhile,
    EndFor,
}

pub fn parse(source: &str) -> Result<Program, Problem> {
    let lines = prepare_lines(source);
    let mut parser = LineParser { lines, pos: 0 };
    let (statements, _) = parser.parse_block(&[], None)?;
    let mut code = Vec::new();
    compile_block(&statements, &mut code);
    let line = statements.last().map(|s| s.line).unwrap_or(0);
    code.push(Instr { op: Op::Halt, line });
    Ok(Program { code })
}

fn prepare_lines(source: &str) -> Vec<Line> {
    source
        .lines()
        .enumerate()
        .filter_map(|(i, raw)| {
            let without_comment = strip_comment(raw);
            let text = without_comment.trim();
            if text.is_empty() {
                None
            } else {
                Some(Line {
                    number: i + 1,
                    text: text.to_string(),
                })
            }
        })
        .collect()
}

pub(crate) fn strip_comment(line: &str) -> &str {
    let mut quote = None;
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let ch = bytes[i];
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                }
            }
            None => {
                if ch == b'"' || ch == b'\'' {
                    quote = Some(ch);
                } else if ch == b'/' && bytes.get(i + 1) == Some(&b'/') {
                    return &line[..i];
                }
            }
        }
        i += 1;
    }
    line
}

/// Case-insensitive keyword prefix with a word boundary; returns the remainder.
fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() < prefix.len() || !s.is_char_boundary(prefix.len()) {
        return None;
    }
    if !s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        return None;
    }
    let rest = &s[prefix.len()..];
    match rest.chars().next() {
        None => Some(rest),
        Some(c) if c.is_whitespace() || c == '(' => Some(rest),
        _ => None,
    }
}

fn strip_outer_parens(s: &str) -> &str {
    let s = s.trim();
    if !(s.starts_with('(') && s.ends_with(')')) {
        return s;
    }
    let mut depth = 0i32;
    let mut in_string = false;
    for (i, ch) in s.char_indices() {
        if ch == '"' {
            in_string = !in_string;
            continue;
        }
        if in_string {
            continue;
        }
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 && i + 1 < s.len() {
                    return s;
                }
            }
            _ => {}
        }
    }
    if depth == 0 {
        s[1..s.len() - 1].trim()
    } else {
        s
    }
}

fn strip_trailing_then(s: &str) -> &str {
    let t = s.trim_end();
    if let Some(idx) = t.rfind(char::is_whitespace) {
        if t[idx + 1..].eq_ignore_ascii_case("then") {
            return t[..idx].trim_end();
        }
    }
    t
}

struct LineParser {
    lines: Vec<Line>,
    pos: usize,
}

impl LineParser {
    fn parse_block(
        &mut self,
        ends: &[EndKind],
        opener: Option<(usize, &str)>,
    ) -> Result<(Vec<Stmt>, Option<BlockEnd>), Problem> {
        let mut statements = Vec::new();
        while self.pos < self.lines.len() {
            let line = self.lines[self.pos].clone();
            let text = line.text.as_str();

            if let Some(rest) = strip_prefix_ci(text, "else if") {
                return self.finish_elseif(statements, ends, rest, line.number);
            }
            if let Some(rest) = strip_prefix_ci(text, "elseif") {
                return self.finish_elseif(statements, ends, rest, line.number);
            }
            if strip_prefix_ci(text, "else").is_some() {
                return self.finish_block(statements, ends, BlockEnd::Else, line.number);
            }
            if strip_prefix_ci(text, "end if").is_some() || strip_prefix_ci(text, "endif").is_some()
            {
                return self.finish_block(statements, ends, BlockEnd::EndIf, line.number);
            }
            if strip_prefix_ci(text, "end while").is_some()
                || strip_prefix_ci(text, "endwhile").is_some()
            {
                return self.finish_block(statements, ends, BlockEnd::EndWhile, line.number);
            }
            if strip_prefix_ci(text, "end for").is_some()
                || strip_prefix_ci(text, "endfor").is_some()
                || strip_prefix_ci(text, "next").is_some()
            {
                return self.finish_block(statements, ends, BlockEnd::EndFor, line.number);
            }
            if strip_prefix_ci(text, "end").is_some() {
                if ends.is_empty() {
                    self.pos += 1;
                    return Ok((statements, None));
                }
                return Err(problem(
                    line.number,
                    "`End` closes the whole program. Use EndIf, EndWhile or EndFor here.",
                ));
            }
            if strip_prefix_ci(text, "start").is_some() {
                if ends.is_empty() {
                    self.pos += 1;
                    continue;
                }
                return Err(problem(
                    line.number,
                    "`Start` is only allowed at the top of the program.",
                ));
            }

            if let Some(rest) = strip_prefix_ci(text, "if") {
                statements.push(self.parse_if(rest, line.number)?);
                continue;
            }
            if let Some(rest) = strip_prefix_ci(text, "while") {
                statements.push(self.parse_while(rest, line.number)?);
                continue;
            }
            if let Some(rest) = strip_prefix_ci(text, "for") {
                statements.push(self.parse_for(rest, line.number)?);
                continue;
            }
            if let Some(rest) = strip_prefix_ci(text, "display")
                .or_else(|| strip_prefix_ci(text, "output"))
                .or_else(|| strip_prefix_ci(text, "print"))
                .or_else(|| strip_prefix_ci(text, "prompt"))
            {
                statements.push(Stmt {
                    line: line.number,
                    kind: StmtKind::Output {
                        expr: parse_output(rest, line.number)?,
                    },
                });
                self.pos += 1;
                continue;
            }
            if let Some(rest) =
                strip_prefix_ci(text, "input").or_else(|| strip_prefix_ci(text, "read"))
            {
                statements.push(self.parse_input(rest, line.number)?);
                self.pos += 1;
                continue;
            }
            if let Some(rest) = strip_prefix_ci(text, "declare") {
                statements.extend(self.parse_declares(rest, line.number)?);
                self.pos += 1;
                continue;
            }
            if let Some(rest) = strip_prefix_ci(text, "set") {
                statements.push(self.parse_plain(rest.trim(), line.number)?);
                self.pos += 1;
                continue;
            }
            if strip_prefix_ci(text, "calculate").is_some() {
                self.pos += 1;
                continue;
            }

            statements.push(self.parse_plain(text, line.number)?);
            self.pos += 1;
        }

        if let Some((line, kind)) = opener {
            let expected = match ends.first() {
                Some(EndKind::EndIf) => "EndIf",
                Some(EndKind::EndWhile) => "EndWhile",
                Some(EndKind::EndFor) => "EndFor",
                _ => "End",
            };
            return Err(problem(
                line,
                format!("This {kind} is missing its {expected}."),
            ));
        }
        Ok((statements, None))
    }

    fn finish_block(
        &mut self,
        statements: Vec<Stmt>,
        ends: &[EndKind],
        end: BlockEnd,
        line: usize,
    ) -> Result<(Vec<Stmt>, Option<BlockEnd>), Problem> {
        let kind = match &end {
            BlockEnd::EndIf => EndKind::EndIf,
            BlockEnd::Else => EndKind::Else,
            BlockEnd::ElseIf(_, _) => EndKind::ElseIf,
            BlockEnd::EndWhile => EndKind::EndWhile,
            BlockEnd::EndFor => EndKind::EndFor,
        };
        if !ends.contains(&kind) {
            let message = match kind {
                EndKind::EndIf => "EndIf without a matching If.",
                EndKind::Else => "Else without a matching If.",
                EndKind::ElseIf => "ElseIf without a matching If.",
                EndKind::EndWhile => "EndWhile without a matching While.",
                EndKind::EndFor => "Next/EndFor without a matching For.",
            };
            return Err(problem(line, message));
        }
        self.pos += 1;
        Ok((statements, Some(end)))
    }

    fn finish_elseif(
        &mut self,
        statements: Vec<Stmt>,
        ends: &[EndKind],
        rest: &str,
        line: usize,
    ) -> Result<(Vec<Stmt>, Option<BlockEnd>), Problem> {
        if !ends.contains(&EndKind::ElseIf) {
            return Err(problem(line, "ElseIf without a matching If."));
        }
        let cond = parse_condition(rest, line, "ElseIf")?;
        self.pos += 1;
        Ok((statements, Some(BlockEnd::ElseIf(cond, line))))
    }

    fn parse_if(&mut self, rest: &str, line: usize) -> Result<Stmt, Problem> {
        let cond = parse_condition(rest, line, "If")?;
        self.pos += 1;
        let (then_body, mut end) = self.parse_block(
            &[EndKind::EndIf, EndKind::Else, EndKind::ElseIf],
            Some((line, "If")),
        )?;
        let mut branches = vec![(cond, then_body, line)];
        let mut else_body = Vec::new();

        loop {
            match end {
                Some(BlockEnd::ElseIf(cond, branch_line)) => {
                    let (body, next) = self.parse_block(
                        &[EndKind::EndIf, EndKind::Else, EndKind::ElseIf],
                        Some((line, "If")),
                    )?;
                    branches.push((cond, body, branch_line));
                    end = next;
                }
                Some(BlockEnd::Else) => {
                    let (body, next) = self.parse_block(&[EndKind::EndIf], Some((line, "If")))?;
                    else_body = body;
                    if !matches!(next, Some(BlockEnd::EndIf)) {
                        return Err(problem(line, "This If is missing its EndIf."));
                    }
                    break;
                }
                Some(BlockEnd::EndIf) => break,
                _ => return Err(problem(line, "This If is missing its EndIf.")),
            }
        }

        Ok(Stmt {
            line,
            kind: StmtKind::If {
                branches,
                else_body,
            },
        })
    }

    fn parse_while(&mut self, rest: &str, line: usize) -> Result<Stmt, Problem> {
        let cond = parse_condition(rest, line, "While")?;
        self.pos += 1;
        let (body, end) = self.parse_block(&[EndKind::EndWhile], Some((line, "While")))?;
        if !matches!(end, Some(BlockEnd::EndWhile)) {
            return Err(problem(line, "This While is missing its EndWhile."));
        }
        Ok(Stmt {
            line,
            kind: StmtKind::While { cond, body },
        })
    }

    fn parse_for(&mut self, rest: &str, line: usize) -> Result<Stmt, Problem> {
        let header_text = strip_outer_parens(rest);
        let header = expr::parse_for(header_text)
            .map_err(|e| problem(line, format!("in the For header: {e}")))?;
        let step = header.step.unwrap_or(Expr::Lit(expr::Value::Num(1.0)));
        let end = header.end.unwrap_or(Expr::Lit(expr::Value::Num(0.0)));
        self.pos += 1;
        let (body, end_block) = self.parse_block(&[EndKind::EndFor], Some((line, "For")))?;
        if !matches!(end_block, Some(BlockEnd::EndFor)) {
            return Err(problem(line, "This For is missing its EndFor."));
        }
        Ok(Stmt {
            line,
            kind: StmtKind::For {
                name: header.name,
                ty: header.ty,
                start: header.start,
                end,
                step,
                cond: header.cond,
                body,
            },
        })
    }

    fn parse_input(&mut self, rest: &str, line: usize) -> Result<Stmt, Problem> {
        let (prompt, name) = match split_input(rest) {
            Some((prompt, name)) => (Some(parse_expr(prompt, line, "the input prompt")?), name),
            None => (None, rest.trim()),
        };
        if name.is_empty() {
            return Err(problem(
                line,
                "Input needs a variable, e.g. Input name or Input \"Name? \", name.",
            ));
        }
        if !expr::is_identifier(name) {
            return Err(problem(
                line,
                format!("`{name}` is not a valid variable name."),
            ));
        }
        Ok(Stmt {
            line,
            kind: StmtKind::Input {
                name: name.to_string(),
                prompt,
            },
        })
    }

    fn parse_declares(&mut self, rest: &str, line: usize) -> Result<Vec<Stmt>, Problem> {
        let rest = rest.trim();
        if rest.is_empty() {
            return Err(problem(line, "Declare needs at least one variable name."));
        }
        let mut ty = None;
        let mut names = rest;
        if let Some(first) = rest.split_whitespace().next() {
            if let Some(found) = DeclTy::from_name(first) {
                ty = Some(found);
                names = rest[first.len()..].trim_start();
            }
        }
        if names.contains('=') {
            let decl = expr::parse_declaration(rest)
                .map_err(|e| problem(line, format!("in the declaration: {e}")))?;
            return Ok(vec![Stmt {
                line,
                kind: StmtKind::Declare {
                    name: decl.name,
                    ty: decl.ty,
                    init: decl.value,
                },
            }]);
        }
        let mut out = Vec::new();
        for name in names.split(|c: char| c == ',' || c.is_whitespace()) {
            let name = name.trim();
            if name.is_empty() {
                continue;
            }
            if !expr::is_identifier(name) {
                return Err(problem(
                    line,
                    format!("`{name}` is not a valid variable name."),
                ));
            }
            out.push(Stmt {
                line,
                kind: StmtKind::Declare {
                    name: name.to_string(),
                    ty,
                    init: None,
                },
            });
        }
        if out.is_empty() {
            return Err(problem(line, "Declare needs at least one variable name."));
        }
        Ok(out)
    }

    fn parse_plain(&mut self, text: &str, line: usize) -> Result<Stmt, Problem> {
        let first = text.split_whitespace().next().unwrap_or("");
        if DeclTy::from_name(first).is_some() {
            if let Ok(decl) = expr::parse_declaration(text) {
                return Ok(Stmt {
                    line,
                    kind: StmtKind::Declare {
                        name: decl.name,
                        ty: decl.ty,
                        init: decl.value,
                    },
                });
            }
        }
        let step = text
            .trim()
            .strip_suffix("++")
            .map(|n| (n, BinOp::Add))
            .or_else(|| text.trim().strip_suffix("--").map(|n| (n, BinOp::Sub)));
        if let Some((name, op)) = step {
            let name = name.trim();
            if expr::is_identifier(name) {
                return Ok(Stmt {
                    line,
                    kind: StmtKind::Assign {
                        name: name.to_string(),
                        expr: Expr::Bin(
                            op,
                            Box::new(Expr::Var(name.to_string())),
                            Box::new(Expr::Lit(Value::Num(1.0))),
                        ),
                    },
                });
            }
        }
        if let Ok((name, e)) = expr::parse_assignment(text) {
            return Ok(Stmt {
                line,
                kind: StmtKind::Assign { name, expr: e },
            });
        }
        Err(problem(
            line,
            "I don't understand this line. Start with Output, Input, If, While, For, a type name, or `name = value`.",
        ))
    }
}

fn parse_condition(rest: &str, line: usize, kind: &str) -> Result<Expr, Problem> {
    let without_then = strip_trailing_then(rest);
    let inner = strip_outer_parens(without_then);
    if inner.trim().is_empty() {
        return Err(problem(line, format!("{kind} needs a condition.")));
    }
    expr::parse(inner).map_err(|e| problem(line, format!("in the {kind} condition: {e}")))
}

/// `Display a, b` prints its values on one line, separated by spaces.
fn parse_output(rest: &str, line: usize) -> Result<Expr, Problem> {
    let mut exprs = Vec::new();
    let mut newline = false;
    for part in split_top_level_commas(rest) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        // Each Display already ends its line, so `newline` only marks one here.
        if part.eq_ignore_ascii_case("newline") {
            newline = true;
            continue;
        }
        exprs.push(parse_expr(part, line, "something to print")?);
    }
    if exprs.is_empty() && newline {
        return Ok(Expr::Lit(Value::Text(String::new())));
    }
    let mut iter = exprs.into_iter();
    let Some(mut expr) = iter.next() else {
        return Err(problem(line, "this statement needs something to print."));
    };
    for next in iter {
        let space = Expr::Lit(Value::Text(" ".to_string()));
        expr = Expr::Bin(
            BinOp::Concat,
            Box::new(expr),
            Box::new(Expr::Bin(BinOp::Concat, Box::new(space), Box::new(next))),
        );
    }
    Ok(expr)
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut depth = 0i32;
    let mut quote = None;
    for (i, ch) in s.char_indices() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                }
            }
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(s[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            },
        }
    }
    parts.push(s[start..].trim());
    parts
}

fn parse_expr(rest: &str, line: usize, what: &str) -> Result<Expr, Problem> {
    let inner = strip_outer_parens(rest);
    if inner.trim().is_empty() {
        return Err(problem(line, format!("this statement needs {what}.")));
    }
    expr::parse(inner).map_err(|e| problem(line, e))
}

fn split_input(rest: &str) -> Option<(&str, &str)> {
    let mut in_string = false;
    let mut depth = 0i32;
    let mut split = None;
    for (i, ch) in rest.char_indices() {
        match ch {
            '"' => in_string = !in_string,
            '(' if !in_string => depth += 1,
            ')' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                split = Some(i);
                break;
            }
            _ => {}
        }
    }
    let i = split?;
    Some((rest[..i].trim(), rest[i + 1..].trim()))
}

fn compile_block(statements: &[Stmt], code: &mut Vec<Instr>) {
    for stmt in statements {
        compile_stmt(stmt, code);
    }
}

fn compile_stmt(stmt: &Stmt, code: &mut Vec<Instr>) {
    let line = stmt.line;
    match &stmt.kind {
        StmtKind::Declare { name, ty, init } => code.push(Instr {
            op: Op::Declare {
                name: name.clone(),
                ty: *ty,
                init: init.clone(),
            },
            line,
        }),
        StmtKind::Assign { name, expr } => code.push(Instr {
            op: Op::Assign {
                name: name.clone(),
                expr: expr.clone(),
            },
            line,
        }),
        StmtKind::Output { expr } => code.push(Instr {
            op: Op::Output { expr: expr.clone() },
            line,
        }),
        StmtKind::Input { name, prompt } => code.push(Instr {
            op: Op::Input {
                name: name.clone(),
                prompt: prompt.clone(),
            },
            line,
        }),
        StmtKind::If {
            branches,
            else_body,
        } => {
            let mut end_jumps = Vec::new();
            let branch_count = branches.len();
            for (i, (cond, body, branch_line)) in branches.iter().enumerate() {
                let jf = code.len();
                code.push(Instr {
                    op: Op::JumpIfFalse {
                        cond: cond.clone(),
                        target: 0,
                    },
                    line: *branch_line,
                });
                compile_block(body, code);
                let is_last = i + 1 == branch_count;
                if is_last && else_body.is_empty() {
                    let target = code.len();
                    patch_jump(&mut code[jf].op, target);
                } else {
                    end_jumps.push(code.len());
                    code.push(Instr {
                        op: Op::Jump { target: 0 },
                        line: *branch_line,
                    });
                    let target = code.len();
                    patch_jump(&mut code[jf].op, target);
                }
            }
            compile_block(else_body, code);
            let end = code.len();
            for jump in end_jumps {
                patch_jump(&mut code[jump].op, end);
            }
        }
        StmtKind::While { cond, body } => {
            let check = code.len();
            let jf = code.len();
            code.push(Instr {
                op: Op::JumpIfFalse {
                    cond: cond.clone(),
                    target: 0,
                },
                line,
            });
            compile_block(body, code);
            code.push(Instr {
                op: Op::Jump { target: check },
                line,
            });
            let exit = code.len();
            patch_jump(&mut code[jf].op, exit);
        }
        StmtKind::For {
            name,
            ty,
            start,
            end,
            step,
            cond,
            body,
        } => {
            code.push(Instr {
                op: Op::ForInit {
                    name: name.clone(),
                    ty: *ty,
                    start: start.clone(),
                },
                line,
            });
            let check = code.len();
            let fc = code.len();
            code.push(Instr {
                op: Op::ForCheck {
                    name: name.clone(),
                    end: end.clone(),
                    step: step.clone(),
                    cond: cond.clone(),
                    target: 0,
                },
                line,
            });
            compile_block(body, code);
            code.push(Instr {
                op: Op::ForNext {
                    name: name.clone(),
                    step: step.clone(),
                    target: check,
                },
                line,
            });
            let exit = code.len();
            patch_jump(&mut code[fc].op, exit);
        }
    }
}

fn patch_jump(op: &mut Op, target: usize) {
    match op {
        Op::JumpIfFalse { target: t, .. } => *t = target,
        Op::Jump { target: t } => *t = target,
        Op::ForCheck { target: t, .. } => *t = target,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hello_program() {
        let program = parse("Output \"hi\"\n").unwrap();
        assert_eq!(program.code.len(), 2);
        assert!(matches!(program.code[1].op, Op::Halt));
    }

    #[test]
    fn start_and_end_wrappers_are_optional() {
        let program = parse("Start\nOutput \"hi\"\nEnd\nOutput \"ignored\"\n").unwrap();
        assert_eq!(program.code.len(), 2);
    }

    #[test]
    fn parses_blocks_and_elseif() {
        let source = "
Integer n = 3
If n > 5
  Output \"big\"
ElseIf n > 2
  Output \"medium\"
Else
  Output \"small\"
EndIf
";
        let program = parse(source).unwrap();
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::JumpIfFalse { .. }))
        );
        assert!(
            program
                .code
                .iter()
                .filter(|i| matches!(i.op, Op::Jump { .. }))
                .count()
                >= 2
        );
    }

    #[test]
    fn parses_for_and_while() {
        let source = "
For Integer i = 1 to 5
  Output i
Next
While (false)
  Output \"never\"
EndWhile
";
        let program = parse(source).unwrap();
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::ForInit { .. }))
        );
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::ForCheck { .. }))
        );
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::ForNext { .. }))
        );
    }

    #[test]
    fn missing_end_is_reported_on_the_opening_line() {
        let err = parse("If true\n  Output \"x\"\n").unwrap_err();
        assert_eq!(err.line, 1);
        assert!(err.message.contains("EndIf"), "{}", err.message);
    }

    #[test]
    fn stray_terminator_is_reported() {
        let err = parse("EndWhile\n").unwrap_err();
        assert_eq!(err.line, 1);
        assert!(err.message.contains("EndWhile"));
    }

    #[test]
    fn comments_and_blank_lines_are_ignored() {
        let source = "// hello\n\nOutput \"hi\" // trailing\n";
        let program = parse(source).unwrap();
        assert_eq!(program.code.len(), 2);
    }

    #[test]
    fn input_prompt_and_variable_parse() {
        let program = parse("Input \"Name? \", name\n").unwrap();
        match &program.code[0].op {
            Op::Input { name, prompt } => {
                assert_eq!(name, "name");
                assert!(prompt.is_some());
            }
            _ => panic!("expected input"),
        }
    }

    #[test]
    fn bad_expression_keeps_the_line() {
        let err = parse("Output 1 +\n").unwrap_err();
        assert_eq!(err.line, 1);
    }

    #[test]
    fn unknown_statement_is_friendly() {
        let err = parse("Frobnicate the thing\n").unwrap_err();
        assert!(err.message.contains("don't understand"));
    }

    #[test]
    fn empty_program_is_valid() {
        assert_eq!(parse("").unwrap().code.len(), 1);
        assert_eq!(parse("// only a comment").unwrap().code.len(), 1);
    }

    #[test]
    fn course_style_statements_parse() {
        let source = "
Start
Declare userResponse, code, price, sizeWH sizeTC
Set engCharge = 55.00
Prompt 'Do you want to start shopping? (Yes/No)'
Read userResponse
IF (userResponse == 'Yes')
  Display 'Welcome!', price
  Calculate total price
  FinalAmount = price * 2
ELSE IF (code == 'WH')
  price = 79.00
ELSE
  Display 'Have a great day!'
ENDIF
END
";
        let program = parse(source).unwrap();
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::Input { .. }))
        );
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::Output { .. }))
        );
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::Assign { .. }))
        );
    }

    #[test]
    fn clothing_store_example_parses() {
        let program = parse(crate::app::CLOTHING_STORE).unwrap();
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::Input { .. }))
        );
        assert!(
            program
                .code
                .iter()
                .filter(|i| matches!(i.op, Op::JumpIfFalse { .. }))
                .count()
                > 4
        );
    }

    #[test]
    fn pasted_word_text_and_missing_commas_are_tolerated() {
        let program = parse(
            "Declare userResponse, price sizeTC\nPrompt 'Add engraving (Yes/No)\u{2019}\nRead userResponse\n",
        )
        .unwrap();
        assert!(
            program
                .code
                .iter()
                .any(|i| matches!(i.op, Op::Input { .. }))
        );
    }

    #[test]
    fn syllabus_programs_run() {
        use crate::interp::{Machine, Status};
        let program = parse(concat!(
            "START\n",
            "DECLARE days, totalDay\n",
            "SET totalDay = 3\n",
            "FOR (days = 1; days <= totalDay; days++)\n",
            "  DISPLAY \"Day \" + days + \" - Number of meals consumed: \"\n",
            "ENDFOR\n",
            "FOR i = 1 TO 2, Step 1\n",
            "  DISPLAY \"Hi\", newline\n",
            "ENDFOR\n",
            "WHILE (days < 6) && (totalDay != 0)\n",
            "  days++\n",
            "ENDWHILE\n",
            "DISPLAY newline\n",
            "END\n",
        ));
        let mut m = Machine::new(program.unwrap());
        m.run(1000);
        assert_eq!(m.status, Status::Finished, "{:?}", m.console);
        let lines: Vec<&str> = m.console.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            lines,
            vec![
                "Day 1 - Number of meals consumed: ",
                "Day 2 - Number of meals consumed: ",
                "Day 3 - Number of meals consumed: ",
                "Hi",
                "Hi",
                "",
            ]
        );
        assert_eq!(m.vars.get("days"), Some(&Value::Num(6.0)));
    }

    #[test]
    fn display_joins_values_on_one_line() {
        use crate::interp::{Machine, Status};
        let mut m = Machine::new(parse("Display 'Total: RM', 5\n").unwrap());
        m.run(10);
        assert_eq!(m.status, Status::Finished);
        assert_eq!(m.console[0].text, "Total: RM 5");
    }
}
