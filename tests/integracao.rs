use ara1735::grafico::grafico_svg;
use ara1735::nucleo::{analyze, demo_input, parse_input};
use ara1735::web::{handle, health_json, PAGE};
use std::collections::BTreeSet;

fn keys_of(seg: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let bytes: Vec<char> = seg.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1; let mut key = String::new();
            while j < bytes.len() && bytes[j] != '"' { key.push(bytes[j]); j += 1; }
            let mut k = j + 1;
            while k < bytes.len() && bytes[k] == ' ' { k += 1; }
            if k < bytes.len() && bytes[k] == ':' && !key.is_empty() { out.insert(key); }
            i = j + 1;
        } else { i += 1; }
    }
    out
}
#[test] fn demo_score_in_range() { let r = analyze(demo_input()); assert!(r.score > 40.0 && r.score < 95.0, "{}", r.score); }
#[test] fn demo_metrics_count() { assert_eq!(analyze(demo_input()).metrics.len(), 4); }
#[test] fn parse_roundtrip() {
    let inp = parse_input(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/game.json")).unwrap());
    let r = analyze(inp); assert!(r.score > 0.0);
}
#[test] fn clamps_extremes() {
    let mut inp = demo_input(); inp.hits = 9999.0;
    let r = analyze(inp); assert!(r.score >= 0.0 && r.score <= 100.0);
}
#[test] fn grafico_is_svg() { let g = grafico_svg(); assert!(g.starts_with("<svg") && g.contains("ARA 1735")); assert_eq!(g, grafico_svg()); }
#[test] fn health_ok() { assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1735\",\"porta\":17350}"); }
#[test] fn api_demo_and_post() {
    let (c, _, b) = handle("GET", "/api/demo", ""); assert_eq!(c, 200); assert!(b.contains("\"score\""));
    let (c, _, b) = handle("POST", "/api/score", "{}"); assert_eq!(c, 200); assert!(b.contains("\"chips\""));
    assert_eq!(handle("GET", "/nope", "").0, 404);
}
#[test] fn page_trilingual() {
    assert!(PAGE.contains("localStorage") && PAGE.contains("ara1735-lang"));
    let en = PAGE.split("\"en\": {").nth(1).unwrap().split("}, \"pt\"").next().unwrap();
    let pt = PAGE.split("\"pt\": {").nth(1).unwrap().split("}, \"es\"").next().unwrap();
    let es = PAGE.split("\"es\": {").nth(1).unwrap().split("}};").next().unwrap();
    assert_eq!(keys_of(en), keys_of(pt)); assert_eq!(keys_of(en), keys_of(es));
    assert!(keys_of(en).len() >= 20);
}
#[test] fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), f)).unwrap();
        assert!(t.contains("README.pt-BR.md") && t.contains("README.es.md") && t.contains("assets/demo.gif"), "{}", f);
    }
}
