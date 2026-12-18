
use ara1755::grafico::grafico_svg;
use ara1755::nucleo::{build, demo_input, parse_input, Input};
use ara1755::web::{handle, health_json, PAGE};
use std::collections::BTreeSet;

#[test] fn demo_seven_judge_math() {
    let r = build(demo_input());
    assert_eq!(r.kept_sum, 25.0);
    assert_eq!(r.total, 75.0);
    assert!((r.kept_avg - 25.0 / 3.0).abs() < 1e-9);
    assert_eq!(r.dropped_high, [8.5, 9.0]);
    assert_eq!(r.dropped_low, [7.5, 8.0]);
    assert_eq!(r.spread, 1.5);
    assert_eq!(r.rating, "excellent");
    assert_eq!(r.kept.iter().filter(|k| **k).count(), 3);
}
#[test] fn trimming_and_ratings() {
    let flat = build(Input { dd: 2.0, judges: [7.0; 7] });
    assert_eq!(flat.total, 42.0);
    assert_eq!(flat.rating, "solid");
    let rough = build(Input { dd: 1.5, judges: [4.0, 4.5, 5.0, 4.0, 5.5, 4.5, 5.0] });
    assert_eq!(rough.rating, "rough");
    let clamped = build(Input { dd: 99.0, judges: [99.0; 7] });
    assert_eq!(clamped.dd, 5.0);
    assert_eq!(clamped.total, 150.0);
}
#[test] fn parse_example_shape() {
    let inp = parse_input("{\"dd\":2.5,\"j1\":7,\"j2\":7,\"j3\":7,\"j4\":7,\"j5\":7,\"j6\":7,\"j7\":7}");
    assert_eq!(build(inp).total, 52.5);
}

#[test] fn health_and_routes() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1755\",\"porta\":17550}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200); assert!(body.contains("\"items\""));
    let (code, _, _) = handle("POST", "/api/score", "{\"dd\": 3.0, \"j1\": 8.5, \"j2\": 8, \"j3\": 9, \"j4\": 8.5, \"j5\": 7.5, \"j6\": 8, \"j7\": 8.5}");
    assert_eq!(code, 200);
    assert_eq!(handle("GET", "/nope", "").0, 404);
}
#[test] fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("#34d399"));
}
fn i18n_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find("const I18N = ").unwrap();
    let seg = &PAGE[start..];
    let lstart = seg.find(&format!("\"{}\":", lang)).unwrap();
    let rest = &seg[lstart..];
    let end = [rest.find("},"), rest.find("};")].into_iter().flatten().min().unwrap_or(rest.len());
    let toks: Vec<&str> = rest[..end].split('"').collect();
    let mut keys = BTreeSet::new();
    for w in toks.windows(2) { if w[1].starts_with(':') { keys.insert(w[0].to_string()); } }
    keys.remove(lang);
    keys
}
#[test] fn trilingual_ui_and_readmes() {
    let (en, pt, es) = (i18n_keys("en"), i18n_keys("pt"), i18n_keys("es"));
    assert!(en.len() >= 30, "keys: {:?}", en);
    assert_eq!(en, pt); assert_eq!(en, es);
    for needle in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage"] {
        assert!(PAGE.contains(needle), "missing {}", needle);
    }
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(txt.contains("README.pt-BR.md") && txt.contains("README.es.md"), "{}", f);
    }
}
