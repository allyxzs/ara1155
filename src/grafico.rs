use crate::nucleo::{fmt_time, plan, PlanInput};

fn kind_color(kind: &str) -> &'static str {
    match kind {
        "meal" => "#ffb26b",
        "sleep" => "#a78bfa",
        "hygiene" => "#67e8f9",
        "play" => "#6ee7a0",
        "study" => "#f9a8d4",
        _ => "#ff7a66", // care
    }
}

/// Day timeline bars per task (planned start + duration), deterministic.
pub fn chart_svg(input: &PlanInput) -> String {
    let s = plan(input).expect("demo plan is valid");
    let height = 120 + s.tasks.len() * 36;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Kids routine timeline\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#1c0d10\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#fff1ec\">ARA 1155 — {} day routine ({}% done)</text>\n",
        height, s.child, s.completion_pct
    ));
    // hour gridlines 06:00..22:00 mapped onto x 220..840 for 0..1440 min
    for h in (6..=22).step_by(4) {
        let x = 220.0 + h as f64 * 60.0 / 1440.0 * 620.0;
        out.push_str(&format!(
            "<line x1=\"{:.1}\" y1=\"66\" x2=\"{:.1}\" y2=\"{}\" stroke=\"#ffffff\" stroke-opacity=\"0.12\"/><text x=\"{:.1}\" y=\"60\" font-family=\"monospace\" font-size=\"13\" fill=\"#f3c6b8\">{:02}:00</text>",
            x, x, height - 16, x - 16.0, h
        ));
    }
    out.push('\n');
    for (i, t) in s.tasks.iter().enumerate() {
        let y = 78 + i * 36;
        let x = 220.0 + t.planned_min as f64 / 1440.0 * 620.0;
        let w = (t.duration_min as f64 / 1440.0 * 620.0).max(6.0);
        let opacity = if t.status == "done" { "1" } else { "0.35" };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#ffd9cf\">{} {}</text>",
            y + 17,
            fmt_time(t.planned_min),
            t.name
        ));
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{}\" width=\"{:.1}\" height=\"22\" rx=\"8\" fill=\"{}\" fill-opacity=\"{}\"/>\n",
            x,
            y,
            w,
            kind_color(&t.kind),
            opacity
        ));
    }
    out.push_str("</svg>\n");
    out
}
