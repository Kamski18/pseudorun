use crate::expr::{self, DeclTy, Value};
use crate::prog::{Instr, Op, Program};
use std::collections::BTreeMap;

const STEP_LIMIT: u64 = 2_000_000;
const CONSOLE_LIMIT: usize = 20_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Running,
    WaitingInput,
    Finished,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LineKind {
    Output,
    Error,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub kind: LineKind,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct Waiting {
    pub name: String,
    pub prompt: Option<String>,
}

pub struct Machine {
    pub program: Program,
    pub pc: usize,
    pub vars: BTreeMap<String, Value>,
    pub types: BTreeMap<String, DeclTy>,
    pub console: Vec<Line>,
    pub status: Status,
    pub active_line: Option<usize>,
    pub error_line: Option<usize>,
    pub steps: u64,
    pub waiting: Option<Waiting>,
}

/// One point in a recorded run, so the progress bar can scrub back to it.
#[derive(Clone)]
pub struct Snapshot {
    pub vars: BTreeMap<String, Value>,
    pub console: Vec<Line>,
    pub pc: usize,
    pub status: Status,
    pub active_line: Option<usize>,
    pub error_line: Option<usize>,
    pub steps: u64,
    pub waiting: Option<Waiting>,
}

impl Machine {
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            vars: self.vars.clone(),
            console: self.console.clone(),
            pc: self.pc,
            status: self.status,
            active_line: self.active_line,
            error_line: self.error_line,
            steps: self.steps,
            waiting: self.waiting.clone(),
        }
    }

    pub fn restore(&mut self, s: &Snapshot) {
        self.vars = s.vars.clone();
        self.console = s.console.clone();
        self.pc = s.pc;
        self.status = s.status;
        self.active_line = s.active_line;
        self.error_line = s.error_line;
        self.steps = s.steps;
        self.waiting = s.waiting.clone();
    }

    pub fn new(program: Program) -> Self {
        Machine {
            program,
            pc: 0,
            vars: BTreeMap::new(),
            types: BTreeMap::new(),
            console: Vec::new(),
            status: Status::Running,
            active_line: None,
            error_line: None,
            steps: 0,
            waiting: None,
        }
    }

    /// Convenience for tests; the app steps one line at a time so it can record a trail.
    #[cfg(test)]
    pub fn run(&mut self, max_steps: usize) {
        for _ in 0..max_steps {
            if self.status != Status::Running {
                break;
            }
            self.step();
        }
    }

    pub fn step(&mut self) {
        if self.status != Status::Running {
            return;
        }
        if self.steps >= STEP_LIMIT {
            self.fail(
                self.active_line.unwrap_or(0),
                "step limit reached - is a loop missing its exit?",
            );
            return;
        }
        let Some(instr) = self.program.code.get(self.pc).cloned() else {
            self.finish();
            return;
        };
        self.steps += 1;
        self.active_line = Some(instr.line);
        if let Err(message) = self.exec(&instr) {
            self.fail(instr.line, &message);
            return;
        }
        if self.status == Status::Running && self.pc >= self.program.code.len() {
            self.finish();
        }
    }

    pub fn submit_input(&mut self, raw: &str) -> Result<(), String> {
        if self.status != Status::WaitingInput {
            return Ok(());
        }
        let Some(waiting) = self.waiting.clone() else {
            return Ok(());
        };
        let value = self.parse_input(&waiting.name, raw)?;
        self.store_var(&waiting.name, value)?;
        self.waiting = None;
        self.status = Status::Running;
        self.pc += 1;
        Ok(())
    }

    pub fn variable_rows(&self) -> Vec<(String, String, String)> {
        self.vars
            .iter()
            .map(|(name, value)| {
                let ty = self
                    .var_type(name)
                    .map(|t| t.label().to_string())
                    .unwrap_or_else(|| value.type_name().to_string());
                (name.clone(), ty, value.display())
            })
            .collect()
    }

    /// Names are looked up without case, the way pseudocode is usually written.
    fn key_of(&self, name: &str) -> Option<String> {
        self.vars
            .keys()
            .find(|k| k.eq_ignore_ascii_case(name))
            .cloned()
    }

    fn var(&self, name: &str) -> Option<&Value> {
        self.vars.get(name).or_else(|| {
            self.vars
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v)
        })
    }

    fn var_type(&self, name: &str) -> Option<DeclTy> {
        self.types
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, t)| *t)
    }

    fn store_var(&mut self, name: &str, value: Value) -> Result<(), String> {
        let value = match self.var_type(name) {
            Some(ty) => ty.coerce(value)?,
            None => value,
        };
        let key = self.key_of(name).unwrap_or_else(|| name.to_string());
        self.vars.insert(key, value);
        Ok(())
    }

    fn exec(&mut self, instr: &Instr) -> Result<(), String> {
        match &instr.op {
            Op::Halt => {
                self.finish();
            }
            Op::Declare { name, ty, init } => {
                if self.key_of(name).is_some() {
                    return Err(format!("`{name}` is already declared"));
                }
                let value = match (ty, init) {
                    (Some(ty), Some(e)) => ty.coerce(expr::eval(e, &self.vars)?)?,
                    (Some(ty), None) => ty.default_value(),
                    (None, Some(e)) => expr::eval(e, &self.vars)?,
                    // An untyped declaration starts blank, ready for Read or assignment.
                    (None, None) => Value::Text(String::new()),
                };
                if let Some(ty) = ty {
                    self.types.insert(name.clone(), *ty);
                }
                self.vars.insert(name.clone(), value);
                self.pc += 1;
            }
            Op::Assign { name, expr } => {
                let value = expr::eval(expr, &self.vars)?;
                self.store_var(name, value)?;
                self.pc += 1;
            }
            Op::Output { expr } => {
                let value = expr::eval(expr, &self.vars)?;
                self.push(LineKind::Output, value.display());
                self.pc += 1;
            }
            Op::Input { name, prompt } => {
                let prompt = match prompt {
                    Some(e) => Some(expr::eval(e, &self.vars)?.display()),
                    None => None,
                };
                self.waiting = Some(Waiting {
                    name: name.clone(),
                    prompt,
                });
                self.status = Status::WaitingInput;
            }
            Op::JumpIfFalse { cond, target } => {
                let value = expr::eval(cond, &self.vars)?;
                let yes = value
                    .boolean()
                    .map_err(|_| "the condition must be Boolean, e.g. count > 3".to_string())?;
                self.pc = if yes { self.pc + 1 } else { *target };
            }
            Op::Jump { target } => {
                self.pc = *target;
            }
            Op::ForInit { name, ty, start } => {
                if self.key_of(name).is_none() {
                    if let Some(ty) = ty {
                        self.types.insert(name.clone(), *ty);
                    }
                    self.vars.insert(name.clone(), Value::Num(0.0));
                }
                let value = expr::eval(start, &self.vars)?.num()?;
                self.store_var(name, Value::Num(value))?;
                self.pc += 1;
            }
            Op::ForCheck {
                name,
                end,
                step,
                cond,
                target,
            } => {
                let current = self
                    .var(name)
                    .ok_or_else(|| format!("the loop variable `{name}` is not defined"))?
                    .num()?;
                let keep = if let Some(cond) = cond {
                    expr::eval(cond, &self.vars)?.boolean()?
                } else {
                    let end = expr::eval(end, &self.vars)?.num()?;
                    let step = expr::eval(step, &self.vars)?.num()?;
                    if step == 0.0 {
                        return Err("the For step cannot be zero".to_string());
                    }
                    if step > 0.0 {
                        current <= end
                    } else {
                        current >= end
                    }
                };
                self.pc = if keep { self.pc + 1 } else { *target };
            }
            Op::ForNext { name, step, target } => {
                let current = self
                    .var(name)
                    .ok_or_else(|| format!("the loop variable `{name}` is not defined"))?
                    .num()?;
                let step = expr::eval(step, &self.vars)?.num()?;
                self.store_var(name, Value::Num(current + step))?;
                self.pc = *target;
            }
        }
        Ok(())
    }

    fn finish(&mut self) {
        self.waiting = None;
        self.status = Status::Finished;
        self.active_line = None;
    }

    fn fail(&mut self, line: usize, message: &str) {
        self.status = Status::Error;
        self.waiting = None;
        self.error_line = if line > 0 { Some(line) } else { None };
        if line > 0 {
            self.active_line = Some(line);
        }
        self.push(
            LineKind::Error,
            if line > 0 {
                format!("Line {line}: {message}")
            } else {
                message.to_string()
            },
        );
    }

    fn push(&mut self, kind: LineKind, text: String) {
        if self.console.len() < CONSOLE_LIMIT {
            self.console.push(Line { kind, text });
        } else if self.console.len() == CONSOLE_LIMIT {
            self.console.push(Line {
                kind: LineKind::Error,
                text: "Console output limit reached; further lines are hidden.".to_string(),
            });
        }
    }

    fn parse_input(&self, name: &str, raw: &str) -> Result<Value, String> {
        let raw = raw.trim();
        match self.var_type(name) {
            Some(DeclTy::Integer) => raw
                .parse::<i64>()
                .map(|n| Value::Num(n as f64))
                .map_err(|_| format!("`{raw}` is not a whole number")),
            Some(DeclTy::Real) => raw
                .parse::<f64>()
                .map(Value::Num)
                .map_err(|_| format!("`{raw}` is not a number")),
            Some(DeclTy::Boolean) => match raw.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" => Ok(Value::Bool(true)),
                "false" | "0" | "no" => Ok(Value::Bool(false)),
                _ => Err(format!("`{raw}` is not True or False")),
            },
            Some(DeclTy::String) => Ok(Value::Text(raw.to_string())),
            None => {
                if let Ok(n) = raw.parse::<f64>() {
                    Ok(Value::Num(n))
                } else if raw.eq_ignore_ascii_case("true") {
                    Ok(Value::Bool(true))
                } else if raw.eq_ignore_ascii_case("false") {
                    Ok(Value::Bool(false))
                } else {
                    Ok(Value::Text(raw.to_string()))
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prog::parse;

    fn machine(source: &str) -> Machine {
        Machine::new(parse(source).unwrap())
    }

    fn output(m: &Machine) -> Vec<String> {
        m.console
            .iter()
            .filter(|l| l.kind == LineKind::Output)
            .map(|l| l.text.clone())
            .collect()
    }

    #[test]
    fn hello_program() {
        let mut m = machine("Output \"Hello, world!\"\n");
        m.run(100);
        assert_eq!(m.status, Status::Finished);
        assert_eq!(output(&m), vec!["Hello, world!"]);
    }

    #[test]
    fn for_loop_sums_a_range() {
        let mut m = machine(
            "
Integer total = 0
For Integer i = 1 to 5
  total = total + i
EndFor
Output total
",
        );
        m.run(1000);
        assert_eq!(m.status, Status::Finished);
        assert_eq!(output(&m), vec!["15"]);
    }

    #[test]
    fn while_loop_counts_down() {
        let mut m = machine(
            "
Integer i = 3
While i > 0
  Output i
  i = i - 1
EndWhile
",
        );
        m.run(1000);
        assert_eq!(output(&m), vec!["3", "2", "1"]);
        assert_eq!(m.status, Status::Finished);
    }

    #[test]
    fn if_elseif_else_picks_one_branch() {
        let mut m = machine(
            "
Integer n = 3
If n > 5
  Output \"big\"
ElseIf n > 2
  Output \"medium\"
Else
  Output \"small\"
EndIf
",
        );
        m.run(100);
        assert_eq!(output(&m), vec!["medium"]);
    }

    #[test]
    fn for_loop_can_step_down() {
        let mut m = machine(
            "
For Integer i = 4 to 0 step -2
  Output i
EndFor
",
        );
        m.run(1000);
        assert_eq!(output(&m), vec!["4", "2", "0"]);
    }

    #[test]
    fn input_waits_then_resumes() {
        let mut m = machine(
            "
Integer n
Input n
Output n * 2
",
        );
        m.run(100);
        assert_eq!(m.status, Status::WaitingInput);
        assert_eq!(m.waiting.as_ref().unwrap().name, "n");
        assert!(m.submit_input("abc").is_err());
        assert_eq!(m.status, Status::WaitingInput);
        m.submit_input("21").unwrap();
        m.run(100);
        assert_eq!(m.status, Status::Finished);
        assert_eq!(output(&m), vec!["42"]);
    }

    #[test]
    fn input_prompt_is_evaluated() {
        let mut m = machine("Input \"Name? \", name\n");
        m.run(10);
        assert_eq!(m.status, Status::WaitingInput);
        assert_eq!(
            m.waiting.as_ref().unwrap().prompt.as_deref(),
            Some("Name? ")
        );
        m.submit_input("Ada").unwrap();
        m.run(10);
        assert_eq!(m.vars.get("name"), Some(&Value::Text("Ada".into())));
    }

    #[test]
    fn integer_assignment_truncates() {
        let mut m = machine("Integer n = 7 / 2\nOutput n\n");
        m.run(100);
        assert_eq!(output(&m), vec!["3"]);
    }

    #[test]
    fn runtime_error_keeps_the_line() {
        let mut m = machine("Integer x = 1 / 0\n");
        m.run(100);
        assert_eq!(m.status, Status::Error);
        assert_eq!(m.error_line, Some(1));
        assert!(m.console.last().unwrap().text.contains("division by zero"));
    }

    #[test]
    fn redeclaring_is_an_error() {
        let mut m = machine("Integer x = 1\nInteger x = 2\n");
        m.run(100);
        assert_eq!(m.status, Status::Error);
        assert_eq!(m.error_line, Some(2));
    }

    #[test]
    fn untyped_declarations_start_blank_and_names_ignore_case() {
        let mut m = machine(
            "
Declare response, total
Read response
Set total = 20
FinalAmount = total * 2
Display 'Answer:', response, FinalAmount
",
        );
        m.run(10);
        assert_eq!(m.status, Status::WaitingInput);
        m.submit_input("Yes").unwrap();
        m.run(20);
        assert_eq!(m.status, Status::Finished);
        assert_eq!(output(&m), vec!["Answer: Yes 40"]);
        assert_eq!(m.vars.get("FinalAmount"), Some(&Value::Num(40.0)));
    }

    #[test]
    fn clothing_store_example_runs() {
        let mut m = machine(crate::app::CLOTHING_STORE);
        m.run(1000);
        assert_eq!(m.status, Status::WaitingInput);
        m.submit_input("Yes").unwrap();
        m.run(1000);
        m.submit_input("WH").unwrap();
        m.run(1000);
        m.submit_input("S").unwrap();
        m.run(1000);
        m.submit_input("1").unwrap();
        m.run(1000);
        assert_eq!(m.status, Status::Finished);
        assert!(output(&m).contains(&"Final Amount to be Paid: RM 53.1".to_string()));
    }

    #[test]
    fn nested_loops_work() {
        let mut m = machine(
            "
For Integer a = 1 to 2
  For Integer b = 1 to 2
    Output a & \"-\" & b
  EndFor
EndFor
",
        );
        m.run(1000);
        assert_eq!(output(&m), vec!["1-1", "1-2", "2-1", "2-2"]);
    }

    #[test]
    fn restore_rewinds_a_run() {
        let mut m = machine("For Integer i = 1 to 3\n\tOutput i\nEndFor\n");
        m.step();
        m.step();
        let mark = m.snapshot();
        let at_mark = (m.pc, m.steps, output(&m));
        m.run(100);
        assert!(output(&m).len() > at_mark.2.len());

        m.restore(&mark);
        assert_eq!((m.pc, m.steps, output(&m)), at_mark);
    }
}
