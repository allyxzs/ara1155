use ara1155::grafico::chart_svg;
use ara1155::json::parse_plan;
use ara1155::nucleo::{demo_input, fmt_time, plan, summary_json, Summary};
use ara1155::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn kind_label(kind: &str, lang: &str) -> &'static str {
    match (kind, lang) {
        ("meal", "pt") => "Refeição",
        ("meal", "es") => "Comida",
        ("meal", _) => "Meal",
        ("sleep", "pt") => "Sono",
        ("sleep", "es") => "Sueño",
        ("sleep", _) => "Sleep",
        ("hygiene", "pt") => "Higiene",
        ("hygiene", "es") => "Higiene",
        ("hygiene", _) => "Hygiene",
        ("play", "pt") => "Brincadeira",
        ("play", "es") => "Juego",
        ("play", _) => "Play",
        ("study", "pt") => "Estudo",
        ("study", "es") => "Estudio",
        ("study", _) => "Study",
        (_, "pt") => "Cuidado",
        (_, "es") => "Cuidado",
        _ => "Care",
    }
}

fn punct_label(p: &str, lang: &str) -> &'static str {
    match (p, lang) {
        ("early", "pt") => "adiantado",
        ("early", "es") => "adelantado",
        ("early", _) => "early",
        ("late", "pt") => "atrasado",
        ("late", "es") => "tarde",
        ("late", _) => "late",
        (_, "pt") => "no horário",
        (_, "es") => "a tiempo",
        _ => "on time",
    }
}

fn show(s: &Summary, lang: &str) {
    let (title, months, done, pending, punct, sleep, meals, next, none) = match lang {
        "pt" => ("Companheiro de Crianças", "meses", "feito", "pendente", "pontualidade", "sono", "refeições", "a seguir", "tudo feito"),
        "es" => ("Compañero de Niños", "meses", "hecho", "pendiente", "puntualidad", "sueño", "comidas", "a continuación", "todo hecho"),
        _ => ("Kids Companion", "months", "done", "pending", "punctuality", "sleep", "meals", "next", "all done"),
    };
    println!("ARA 1155 — {} · {}, {} {} · 2026-12-17", title, s.child, s.age_months, months);
    for t in &s.tasks {
        match t.done_min {
            Some(d) => println!(
                "- {} {:<16} [{:<10}] {} {} ({:+} min, {}) · {} min",
                fmt_time(t.planned_min), t.name, kind_label(&t.kind, lang), done,
                fmt_time(d), t.delta_min.unwrap_or(0), punct_label(t.punctuality, lang),
                t.duration_min
            ),
            None => println!(
                "- {} {:<16} [{:<10}] {} · {} min",
                fmt_time(t.planned_min), t.name, kind_label(&t.kind, lang), pending,
                t.duration_min
            ),
        }
    }
    let next_txt = match (&s.next_task, s.next_planned_min) {
        (Some(n), Some(m)) => format!("{} {} {}", next, n, fmt_time(m)),
        _ => none.to_string(),
    };
    println!(
        "{}/{} {} ({:.1}%) · {} {:.1}% · {} {} min · {} {} min · {}",
        s.done_count, s.total, done, s.completion_pct, punct, s.punctuality_pct,
        sleep, s.sleep_minutes, meals, s.meal_minutes, next_txt
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11550").expect("bind 127.0.0.1:11550");
    println!("ARA 1155 Kids Companion at http://127.0.0.1:11550");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1155\",\"porta\":11550}");
        } else if first.starts_with("GET /api/demo") {
            let s = plan(&demo_input()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_plan(body).and_then(|p| plan(&p)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1155::json::escape(&e))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1155 1.0.0"),
        "demo" => show(&plan(&demo_input()).unwrap(), lang),
        "plan" | "rotina" => {
            let path = args.get(1).expect("usage: ara1155 plan exemplo/rotina.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let input = parse_plan(&raw).expect("parse plan");
            show(&plan(&input).expect("plan"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_input())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
