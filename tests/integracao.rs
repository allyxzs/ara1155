use ara1155::grafico::chart_svg;
use ara1155::json::parse_plan;
use ara1155::nucleo::{demo_input, fmt_time, plan, punctuality, summary_json, PlanInput, Task};
use ara1155::web::PAGE;

fn task(name: &str, kind: &str, planned: i32, done: Option<i32>, dur: i32) -> Task {
    Task { name: name.into(), kind: kind.into(), planned_min: planned, done_min: done, duration_min: dur }
}

#[test]
fn demo_summary() {
    let s = plan(&demo_input()).unwrap();
    assert_eq!(s.child, "Luna");
    assert_eq!(s.age_months, 48);
    assert_eq!(s.total, 11);
    assert_eq!(s.done_count, 6);
    assert_eq!(s.pending_count, 5);
    assert_eq!(s.completion_pct, 54.5);
    assert_eq!(s.on_time_count, 5); // Brush teeth +40 is late
    assert_eq!(s.punctuality_pct, 83.3);
    assert_eq!(s.sleep_minutes, 90); // nap done; night sleep pending
    assert_eq!(s.meal_minutes, 60); // breakfast 25 + lunch 35
    assert_eq!(s.sleep_planned_minutes, 690);
    assert_eq!(s.meal_planned_minutes, 90);
    assert_eq!(s.next_task.as_deref(), Some("Reading"));
    assert_eq!(s.next_planned_min, Some(960));
    assert_eq!(s.pending.len(), 5);
}

#[test]
fn punctuality_boundaries() {
    assert_eq!(punctuality(0), "on_time");
    assert_eq!(punctuality(30), "on_time");
    assert_eq!(punctuality(-30), "on_time");
    assert_eq!(punctuality(31), "late");
    assert_eq!(punctuality(-31), "early");
}

#[test]
fn sorting_next_and_all_done() {
    let input = PlanInput {
        child: "Theo".into(),
        age_months: 24,
        tasks: vec![
            task("Dinner", "meal", 1140, None, 30),
            task("Breakfast", "meal", 450, Some(400), 20), // early by 50
            task("Nap", "sleep", 780, Some(780), 120),
        ],
    };
    let s = plan(&input).unwrap();
    assert_eq!(s.tasks[0].name, "Breakfast");
    assert_eq!(s.tasks[0].punctuality, "early");
    assert_eq!(s.next_task.as_deref(), Some("Dinner"));
    assert_eq!(s.sleep_minutes, 120);
    let done_input = PlanInput {
        child: "Theo".into(),
        age_months: 0,
        tasks: vec![task("Milk", "meal", 360, Some(360), 15)],
    };
    let s2 = plan(&done_input).unwrap();
    assert_eq!(s2.completion_pct, 100.0);
    assert_eq!(s2.next_task, None);
    assert!(summary_json(&s2).contains("\"next_task\":null"));
}

#[test]
fn validation_errors() {
    let base = |age: i32, tasks: Vec<Task>| PlanInput { child: "Luna".into(), age_months: age, tasks };
    let ok = vec![task("Nap", "sleep", 780, None, 90)];
    assert!(plan(&base(-1, ok.clone())).is_err());
    assert!(plan(&base(217, ok.clone())).is_err());
    assert!(plan(&base(48, vec![])).is_err());
    assert!(plan(&base(48, vec![task("X", "magic", 100, None, 10)])).is_err());
    assert!(plan(&base(48, vec![task("X", "play", 1440, None, 10)])).is_err());
    assert!(plan(&base(48, vec![task("X", "play", 100, Some(1500), 10)])).is_err());
    assert!(plan(&base(48, vec![task("X", "play", 100, None, 0)])).is_err());
    assert!(plan(&base(48, vec![task("X", "play", 100, None, 721)])).is_err());
    assert!(plan(&base(48, vec![task("", "play", 100, None, 10)])).is_err());
    let no_child = PlanInput { child: " ".into(), age_months: 48, tasks: ok };
    assert!(plan(&no_child).is_err());
    assert!(parse_plan("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/rotina.json").unwrap();
    let input = parse_plan(&raw).unwrap();
    assert_eq!(input.child, "Luna");
    assert_eq!(input.tasks.len(), 11);
    assert_eq!(input.tasks[6].done_min, None); // Reading pending (null)
    let s = plan(&input).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"agent\":\"ara1155\""));
    assert!(json.contains("\"completion_pct\":54.5"));
    assert!(json.contains("\"next_task\":\"Reading\""));
    assert!(json.contains("\"done_min\":null"));
}

#[test]
fn fmt_time_works() {
    assert_eq!(fmt_time(0), "00:00");
    assert_eq!(fmt_time(450), "07:30");
    assert_eq!(fmt_time(1230), "20:30");
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_input()), chart_svg(&demo_input()));
    let svg = chart_svg(&demo_input());
    assert!(svg.contains("Luna"));
    assert!(svg.contains("Night sleep"));
    assert!(svg.contains("54.5%"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1155-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "document.documentElement.lang"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every dictionary key must exist in all three languages.
    for key in ["title", "subtitle", "arc_label", "done_of", "punctuality", "sleep",
                "meals", "next_task", "pending", "timeline", "try", "tryhint",
                "analyze", "limits", "age", "months", "planned", "done_at",
                "not_yet", "on_time", "early", "late", "kind_meal", "kind_sleep",
                "kind_hygiene", "kind_play", "kind_care", "kind_study", "min",
                "none", "ok", "err"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
    // Honest health disclaimer in all three languages.
    for needle in ["does not replace a pediatrician", "Não substitui pediatra",
                   "No sustituye a un pediatra"] {
        assert!(PAGE.contains(needle), "missing disclaimer {needle}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/logo.svg", "assets/print.png",
                     "assets/grafico.svg", "11550", "/api/plan"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("does **not** replace a pediatrician"));
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    assert!(pt.contains("Não substitui pediatra"));
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(es.contains("No sustituye a un pediatra"));
}
