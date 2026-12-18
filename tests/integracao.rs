
use ara1583::{analyze, chart_svg, demo_items, parse, PAGE};
#[test] fn demo_count() { assert_eq!(analyze(&demo_items()).count, demo_items().len()); }
#[test] fn demo_totals() { let r = analyze(&demo_items()); assert!(r.total > 0.0 && r.stake >= 0.0); }
#[test] fn score_range() { let s = analyze(&demo_items()).score; assert!((0.0..=100.0).contains(&s)); }
#[test] fn chart_deterministic() { assert_eq!(chart_svg(), chart_svg()); assert!(chart_svg().contains("#4ade80")); }
#[test] fn json_roundtrip() { assert!(analyze(&demo_items()).to_json().contains("\"count\"")); }

#[test] fn cancelled_full_refund() {
    let v = parse(r#"{"incidents":[{"label":"x","mode":"bus","issue":"cancelled","delay_min":0,"fare":10,"documented":true,"days_ago":1}]}"#).unwrap();
    assert_eq!(analyze(&v.arr("incidents")).stake, 10.0); }
#[test] fn long_delay_half() {
    let v = parse(r#"{"incidents":[{"label":"x","mode":"train","issue":"delay","delay_min":180,"fare":20,"documented":true,"days_ago":1}]}"#).unwrap();
    assert_eq!(analyze(&v.arr("incidents")).stake, 10.0); }
#[test] fn accessibility_flagged() {
    assert!(analyze(&demo_items()).items.iter().any(|i| i.notes.contains(&"accessibility_priority".to_string()))); }

#[test] fn trilingual_page() {
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1583-lang", "not legal advice"] {
        assert!(PAGE.contains(s), "{}", s); }
    for k in ["subtitle", "disclaimer", "analyze", "total", "stake"] {
        assert_eq!(PAGE.matches(&format!("\"{}\":", k)).count(), 3, "{}", k); } }
#[test] fn readmes_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for o in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(t.contains(o), "{} {}", f, o); } } }
