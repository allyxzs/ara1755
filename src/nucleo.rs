//! Diving score core: seven-judge panel, drop two high and two low,
//! sum the middle three and multiply by the degree of difficulty.
//! Deterministic, stdlib only.
#[derive(Clone, Copy, Debug)]
pub struct Input { pub dd: f64, pub judges: [f64; 7] }
#[derive(Clone, Debug)]
pub struct Report {
    pub dd: f64, pub judges: [f64; 7], pub kept: [bool; 7],
    pub kept_sum: f64, pub kept_avg: f64, pub total: f64,
    pub dropped_high: [f64; 2], pub dropped_low: [f64; 2],
    pub spread: f64, pub rating: &'static str,
}
pub fn build(inp: Input) -> Report {
    let dd = inp.dd.clamp(0.1, 5.0);
    let judges: [f64; 7] = inp.judges.map(|j| j.clamp(0.0, 10.0));
    let mut order: Vec<usize> = (0..7).collect();
    order.sort_by(|&a, &b| judges[a].partial_cmp(&judges[b]).unwrap());
    let mut kept = [false; 7];
    for &i in &order[2..5] { kept[i] = true; }
    let kept_sum: f64 = (0..7).filter(|&i| kept[i]).map(|i| judges[i]).sum();
    let total = kept_sum * dd;
    let rating = if total >= 70.0 { "excellent" } else if total >= 55.0 { "strong" }
        else if total >= 40.0 { "solid" } else { "rough" };
    Report {
        dd, judges, kept, kept_sum, kept_avg: kept_sum / 3.0, total,
        dropped_low: [judges[order[0]], judges[order[1]]],
        dropped_high: [judges[order[5]], judges[order[6]]],
        spread: judges[order[6]] - judges[order[0]], rating,
    }
}
pub fn demo_input() -> Input { Input { dd: 3.0, judges: [8.5, 8.0, 9.0, 8.5, 7.5, 8.0, 8.5] } }
fn num_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let s = rest[colon + 1..].trim_start();
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(s.len());
    s[..end].parse::<f64>().ok()
}
pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    let mut judges = d.judges;
    for i in 0..7 {
        if let Some(v) = num_after(text, &format!("j{}", i + 1)) { judges[i] = v; }
    }
    Input { dd: num_after(text, "dd").unwrap_or(d.dd), judges }
}
pub fn report_json(r: &Report) -> String {
    let items: Vec<String> = (0..7).map(|i| format!(
        "{{\"k\":\"judge{}\",\"detail\":\"{:.1} {}\"}}", i + 1, r.judges[i],
        if r.kept[i] { "✓" } else { "✕" })).collect();
    let values: Vec<String> = r.judges.iter().map(|j| format!("{:.1}", j)).collect();
    format!(
        "{{\"metrics\":[{{\"k\":\"total\",\"v\":\"{:.1}\"}},{{\"k\":\"kept_sum\",\"v\":\"{:.1}\"}},{{\"k\":\"kept_avg\",\"v\":\"{:.2}\"}},{{\"k\":\"dd\",\"v\":\"{:.1}\"}}],\"rows\":[{{\"k\":\"dropped_high\",\"v\":\"{:.1} · {:.1}\"}},{{\"k\":\"dropped_low\",\"v\":\"{:.1} · {:.1}\"}},{{\"k\":\"spread\",\"v\":\"{:.1}\"}},{{\"k\":\"rating\",\"v\":\"@rec_{}\"}}],\"hero\":{{\"values\":[{}]}},\"items\":[{}]}}",
        r.total, r.kept_sum, r.kept_avg, r.dd,
        r.dropped_high[0], r.dropped_high[1], r.dropped_low[0], r.dropped_low[1],
        r.spread, r.rating, values.join(","), items.join(","))
}
pub fn demo_json() -> String { report_json(&build(demo_input())) }
pub fn print_report(r: &Report) {
    for i in 0..7 {
        println!("judge {}  {:.1}  {}", i + 1, r.judges[i], if r.kept[i] { "kept" } else { "dropped" });
    }
    println!("kept sum {:.1} (avg {:.2}) x DD {:.1} = {:.1}", r.kept_sum, r.kept_avg, r.dd, r.total);
    println!("dropped high {:.1}/{:.1} | dropped low {:.1}/{:.1} | spread {:.1} | rating: {}",
        r.dropped_high[0], r.dropped_high[1], r.dropped_low[0], r.dropped_low[1], r.spread, r.rating);
}
