
use ara1583::{analyze, chart_svg, demo_items, parse, serve, Summary};
fn show(res: &Summary, lang: &str) {
    let title = match lang { "pt" => "ARA 1583 — Public Transport Rights (demonstração, 2026-12-18)",
        "es" => "ARA 1583 — Public Transport Rights (demostración, 2026-12-18)",
        _ => "ARA 1583 — Public Transport Rights (demo, 2026-12-18)" };
    println!("{}", title);
    for i in &res.items { println!("- {:<28} {:>10.2}  stake {:>9.2}  {}  {}", i.label, i.amount, i.value, i.status, i.notes.join(",")); }
    println!("{} items · total {:.2} · stake {:.2} · score {:.1}%", res.count, res.total, res.stake, res.score);
    println!("Educational planning only — not legal advice.");
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    match args.first().map(|s| s.as_str()).unwrap_or("demo") {
        "--version" | "version" => println!("ara1583 1.0.0"),
        "demo" => show(&analyze(&demo_items()), lang),
        "plan" => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: ara1583 plan exemplo/incidents.json"); std::process::exit(2) });
            let data = std::fs::read_to_string(path).expect("read example");
            let v = parse(&data).expect("parse json");
            show(&analyze(&v.arr("incidents")), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        other => { eprintln!("unknown command {}", other); std::process::exit(2); }
    }
}
