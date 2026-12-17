//! Minimal JSON helpers (no external crates): parse a routine plan, escape strings.
use crate::nucleo::{PlanInput, Task};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None; // null or missing
    }
    rest[..end].parse().ok()
}

/// Parse {"child":"Luna","age_months":48,"tasks":[{...}, ...]}.
/// A task's "done_min" may be a number or null (pending).
pub fn parse_plan(input: &str) -> Result<PlanInput, String> {
    let child = field_str(input, "child").ok_or("missing child")?;
    let age_months = field_num(input, "age_months").ok_or("missing age_months")? as i32;
    let mut tasks = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for (i, c) in input.char_indices() {
        match c {
            '{' => stack.push(i),
            '}' => {
                if let Some(s) = stack.pop() {
                    let obj = &input[s..=i];
                    // Task objects carry "kind"; the outer object carries "tasks".
                    if obj.contains("\"kind\"") && !obj.contains("\"tasks\"") {
                        tasks.push(Task {
                            name: field_str(obj, "name").ok_or("task missing name")?,
                            kind: field_str(obj, "kind").ok_or("task missing kind")?,
                            planned_min: field_num(obj, "planned_min")
                                .ok_or("task missing planned_min")? as i32,
                            done_min: field_num(obj, "done_min").map(|v| v as i32),
                            duration_min: field_num(obj, "duration_min")
                                .ok_or("task missing duration_min")? as i32,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    if tasks.is_empty() {
        return Err("no tasks found".into());
    }
    Ok(PlanInput { child, age_months, tasks })
}
