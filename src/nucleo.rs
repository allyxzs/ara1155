//! Core of ARA 1155 Kids Companion: a child's day routine — completion,
//! punctuality (±30 min), pending/next task, sleep and meal minutes.

pub const KINDS: [&str; 6] = ["meal", "sleep", "hygiene", "play", "care", "study"];

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub name: String,
    pub kind: String, // meal|sleep|hygiene|play|care|study
    pub planned_min: i32,
    pub done_min: Option<i32>,
    pub duration_min: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanInput {
    pub child: String,
    pub age_months: i32,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TaskResult {
    pub name: String,
    pub kind: String,
    pub planned_min: i32,
    pub done_min: Option<i32>,
    pub duration_min: i32,
    pub status: &'static str,      // done|pending
    pub punctuality: &'static str, // on_time|early|late|pending
    pub delta_min: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub child: String,
    pub age_months: i32,
    pub total: usize,
    pub done_count: usize,
    pub pending_count: usize,
    pub completion_pct: f64,
    pub on_time_count: usize,
    pub punctuality_pct: f64, // share of done tasks within ±30 min
    pub sleep_minutes: i32,   // done sleep tasks
    pub meal_minutes: i32,    // done meal tasks
    pub sleep_planned_minutes: i32,
    pub meal_planned_minutes: i32,
    pub next_task: Option<String>,
    pub next_planned_min: Option<i32>,
    pub pending: Vec<String>,
    pub tasks: Vec<TaskResult>, // sorted by planned time
}

pub fn fmt_time(min: i32) -> String {
    format!("{:02}:{:02}", min / 60, min % 60)
}

/// Punctuality of a done task: within ±30 minutes counts as on time.
pub fn punctuality(delta_min: i32) -> &'static str {
    if delta_min < -30 {
        "early"
    } else if delta_min > 30 {
        "late"
    } else {
        "on_time"
    }
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn plan(input: &PlanInput) -> Result<Summary, String> {
    if input.child.trim().is_empty() {
        return Err("child name is empty".into());
    }
    if !(0..=216).contains(&input.age_months) {
        return Err(format!("age_months {} out of 0..=216", input.age_months));
    }
    if input.tasks.is_empty() {
        return Err("no tasks".into());
    }
    for t in &input.tasks {
        if t.name.trim().is_empty() {
            return Err("task without name".into());
        }
        if !KINDS.contains(&t.kind.as_str()) {
            return Err(format!("unknown kind '{}' in {}", t.kind, t.name));
        }
        if !(0..=1439).contains(&t.planned_min) {
            return Err(format!("planned_min out of 0..=1439 in {}", t.name));
        }
        if let Some(d) = t.done_min {
            if !(0..=1439).contains(&d) {
                return Err(format!("done_min out of 0..=1439 in {}", t.name));
            }
        }
        if !(1..=720).contains(&t.duration_min) {
            return Err(format!("duration_min out of 1..=720 in {}", t.name));
        }
    }
    let mut sorted = input.tasks.clone();
    sorted.sort_by_key(|t| t.planned_min);
    let mut tasks = Vec::new();
    let mut pending = Vec::new();
    let (mut done_count, mut on_time_count) = (0usize, 0usize);
    let (mut sleep_minutes, mut meal_minutes) = (0i32, 0i32);
    let (mut sleep_planned, mut meal_planned) = (0i32, 0i32);
    for t in &sorted {
        match t.kind.as_str() {
            "sleep" => sleep_planned += t.duration_min,
            "meal" => meal_planned += t.duration_min,
            _ => {}
        }
        let (status, punct, delta) = match t.done_min {
            Some(d) => {
                done_count += 1;
                let delta = d - t.planned_min;
                let p = punctuality(delta);
                if p == "on_time" {
                    on_time_count += 1;
                }
                match t.kind.as_str() {
                    "sleep" => sleep_minutes += t.duration_min,
                    "meal" => meal_minutes += t.duration_min,
                    _ => {}
                }
                ("done", p, Some(delta))
            }
            None => {
                pending.push(t.name.clone());
                ("pending", "pending", None)
            }
        };
        tasks.push(TaskResult {
            name: t.name.clone(),
            kind: t.kind.clone(),
            planned_min: t.planned_min,
            done_min: t.done_min,
            duration_min: t.duration_min,
            status,
            punctuality: punct,
            delta_min: delta,
        });
    }
    let next = tasks.iter().find(|t| t.status == "pending");
    let total = tasks.len();
    Ok(Summary {
        child: input.child.clone(),
        age_months: input.age_months,
        total,
        done_count,
        pending_count: total - done_count,
        completion_pct: round1(done_count as f64 * 100.0 / total as f64),
        on_time_count,
        punctuality_pct: if done_count == 0 {
            0.0
        } else {
            round1(on_time_count as f64 * 100.0 / done_count as f64)
        },
        sleep_minutes,
        meal_minutes,
        sleep_planned_minutes: sleep_planned,
        meal_planned_minutes: meal_planned,
        next_task: next.map(|t| t.name.clone()),
        next_planned_min: next.map(|t| t.planned_min),
        pending,
        tasks,
    })
}

fn task(name: &str, kind: &str, planned: i32, done: Option<i32>, dur: i32) -> Task {
    Task {
        name: name.into(),
        kind: kind.into(),
        planned_min: planned,
        done_min: done,
        duration_min: dur,
    }
}

/// Deterministic fictional demo day (reference date 2026-12-17).
pub fn demo_input() -> PlanInput {
    PlanInput {
        child: "Luna".into(),
        age_months: 48,
        tasks: vec![
            task("Wake up", "care", 420, Some(415), 10),
            task("Breakfast", "meal", 450, Some(455), 25),
            task("Brush teeth", "hygiene", 480, Some(520), 5),
            task("Play in the park", "play", 540, Some(535), 60),
            task("Lunch", "meal", 720, Some(710), 35),
            task("Nap", "sleep", 780, Some(795), 90),
            task("Reading", "study", 960, None, 30),
            task("Bath", "hygiene", 1080, None, 20),
            task("Dinner", "meal", 1140, None, 30),
            task("Bedtime story", "care", 1200, None, 15),
            task("Night sleep", "sleep", 1230, None, 600),
        ],
    }
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let items: Vec<String> = s
        .tasks
        .iter()
        .map(|t| {
            let done = t.done_min.map(|d| d.to_string()).unwrap_or_else(|| "null".into());
            let delta = t.delta_min.map(|d| d.to_string()).unwrap_or_else(|| "null".into());
            format!(
                "{{\"name\":\"{}\",\"kind\":\"{}\",\"planned_min\":{},\"done_min\":{},\"duration_min\":{},\"status\":\"{}\",\"punctuality\":\"{}\",\"delta_min\":{}}}",
                esc(&t.name), t.kind, t.planned_min, done, t.duration_min, t.status,
                t.punctuality, delta
            )
        })
        .collect();
    let pending: Vec<String> = s.pending.iter().map(|p| format!("\"{}\"", esc(p))).collect();
    let next_task = s
        .next_task
        .as_ref()
        .map(|n| format!("\"{}\"", esc(n)))
        .unwrap_or_else(|| "null".into());
    let next_min = s
        .next_planned_min
        .map(|n| n.to_string())
        .unwrap_or_else(|| "null".into());
    format!(
        "{{\"agent\":\"ara1155\",\"date\":\"2026-12-17\",\"child\":\"{}\",\"age_months\":{},\"total\":{},\"done\":{},\"pending_count\":{},\"completion_pct\":{},\"on_time\":{},\"punctuality_pct\":{},\"sleep_minutes\":{},\"meal_minutes\":{},\"sleep_planned_minutes\":{},\"meal_planned_minutes\":{},\"next_task\":{},\"next_planned_min\":{},\"pending\":[{}],\"tasks\":[{}]}}",
        esc(&s.child), s.age_months, s.total, s.done_count, s.pending_count,
        s.completion_pct, s.on_time_count, s.punctuality_pct, s.sleep_minutes,
        s.meal_minutes, s.sleep_planned_minutes, s.meal_planned_minutes,
        next_task, next_min, pending.join(","), items.join(",")
    )
}
