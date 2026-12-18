
//! ARA 1583 — Public Transport Rights. Stdlib only, no external crates.
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;

#[derive(Debug, Clone)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(BTreeMap<String, Json>) }
impl Json {
    pub fn num(&self, k: &str) -> f64 { if let Json::Obj(m) = self { if let Some(Json::Num(v)) = m.get(k) { return *v; } } 0.0 }
    pub fn s(&self, k: &str) -> String { if let Json::Obj(m) = self { if let Some(Json::Str(v)) = m.get(k) { return v.clone(); } } String::new() }
    pub fn b(&self, k: &str) -> bool { if let Json::Obj(m) = self { if let Some(Json::Bool(v)) = m.get(k) { return *v; } } false }
    pub fn arr(&self, k: &str) -> Vec<Json> { if let Json::Obj(m) = self { if let Some(Json::Arr(v)) = m.get(k) { return v.clone(); } } vec![] }
}
pub fn parse(src: &str) -> Result<Json, String> {
    let b: Vec<char> = src.chars().collect(); let mut i = 0usize;
    fn ws(b: &[char], i: &mut usize) { while *i < b.len() && b[*i].is_whitespace() { *i += 1; } }
    fn val(b: &[char], i: &mut usize) -> Result<Json, String> {
        ws(b, i); if *i >= b.len() { return Err("eof".into()); }
        match b[*i] {
            '{' => { *i += 1; let mut m = BTreeMap::new(); ws(b, i);
                if *i < b.len() && b[*i] == '}' { *i += 1; return Ok(Json::Obj(m)); }
                loop { let k = match val(b, i)? { Json::Str(s) => s, _ => return Err("key".into()) };
                    ws(b, i); if *i >= b.len() || b[*i] != ':' { return Err("colon".into()); } *i += 1;
                    let v = val(b, i)?; m.insert(k, v); ws(b, i);
                    if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                    if *i < b.len() && b[*i] == '}' { *i += 1; break; } return Err("obj".into()); }
                Ok(Json::Obj(m)) }
            '[' => { *i += 1; let mut a = vec![]; ws(b, i);
                if *i < b.len() && b[*i] == ']' { *i += 1; return Ok(Json::Arr(a)); }
                loop { a.push(val(b, i)?); ws(b, i);
                    if *i < b.len() && b[*i] == ',' { *i += 1; continue; }
                    if *i < b.len() && b[*i] == ']' { *i += 1; break; } return Err("arr".into()); }
                Ok(Json::Arr(a)) }
            '"' => { *i += 1; let mut s = String::new();
                while *i < b.len() && b[*i] != '"' { if b[*i] == '\\' { *i += 1; if *i < b.len() {
                    if b[*i]=='u' { let hex:String=b[*i+1..(*i+5).min(b.len())].iter().collect();
                        s.push(char::from_u32(u32::from_str_radix(&hex,16).unwrap_or(0xfffd)).unwrap_or('\u{fffd}')); *i+=4; }
                    else { s.push(match b[*i] { 'n' => '\n', 't' => '\t', 'r' => '\r', c => c }); } } }
                    else { s.push(b[*i]); } *i += 1; }
                *i += 1; Ok(Json::Str(s)) }
            't' => { *i += 4; Ok(Json::Bool(true)) }
            'f' => { *i += 5; Ok(Json::Bool(false)) }
            'n' => { *i += 4; Ok(Json::Null) }
            _ => { let st = *i; while *i < b.len() && (b[*i].is_ascii_digit() || "-+.eE".contains(b[*i])) { *i += 1; }
                let t: String = b[st..*i].iter().collect();
                t.parse::<f64>().map(Json::Num).map_err(|_| "num".to_string()) }
        }
    }
    let v = val(&b, &mut i)?; Ok(v)
}
pub fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn r2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
#[derive(Debug)]
pub struct Item { pub label: String, pub amount: f64, pub value: f64, pub status: String, pub notes: Vec<String> }
#[derive(Debug)]
pub struct Summary { pub count: usize, pub total: f64, pub stake: f64, pub score: f64, pub items: Vec<Item> }
impl Summary {
    pub fn to_json(&self) -> String {
        let items: Vec<String> = self.items.iter().map(|i| format!(
            "{{\"label\":\"{}\",\"amount\":{:.2},\"value\":{:.2},\"status\":\"{}\",\"notes\":[{}]}}",
            esc(&i.label), i.amount, i.value, i.status,
            i.notes.iter().map(|n| format!("\"{}\"", n)).collect::<Vec<_>>().join(","))).collect();
        format!("{{\"count\":{},\"total\":{:.2},\"stake\":{:.2},\"score\":{:.1},\"items\":[{}]}}",
            self.count, self.total, self.stake, self.score, items.join(","))
    }
}
pub const DEMO_JSON: &str = "{\"incidents\": [{\"label\": \"Bus 42 \\u00b7 morning\", \"mode\": \"bus\", \"issue\": \"delay\", \"delay_min\": 75, \"fare\": 5.5, \"documented\": true, \"days_ago\": 3}, {\"label\": \"Metro line 2\", \"mode\": \"metro\", \"issue\": \"cancelled\", \"delay_min\": 0, \"fare\": 5.5, \"documented\": true, \"days_ago\": 10}, {\"label\": \"Train to airport\", \"mode\": \"train\", \"issue\": \"delay\", \"delay_min\": 140, \"fare\": 18.0, \"documented\": false, \"days_ago\": 45}, {\"label\": \"Bus 7 \\u00b7 lift broken\", \"mode\": \"bus\", \"issue\": \"accessibility\", \"delay_min\": 30, \"fare\": 5.5, \"documented\": true, \"days_ago\": 6}, {\"label\": \"Metro line 4\", \"mode\": \"metro\", \"issue\": \"overcharge\", \"delay_min\": 0, \"fare\": 11.0, \"documented\": true, \"days_ago\": 2}, {\"label\": \"Night bus 900\", \"mode\": \"bus\", \"issue\": \"delay\", \"delay_min\": 25, \"fare\": 5.5, \"documented\": false, \"days_ago\": 90}]}";
pub fn demo_items() -> Vec<Json> { parse(DEMO_JSON).unwrap().arr("incidents") }

pub fn analyze(items:&[Json])->Summary{
 let mut s=Summary{count:items.len(),total:0.0,stake:0.0,score:0.0,items:vec![]};
 let mut documented=0;
 for it in items{
  let fare=it.num("fare"); let issue=it.s("issue"); let delay=it.num("delay_min");
  let refund=match issue.as_str(){
   "cancelled"=>fare,
   "overcharge"=>fare*0.5,
   "delay" if delay>=120.0=>fare*0.5,
   "delay" if delay>=60.0=>fare*0.25,
   _=>0.0};
  let mut notes:Vec<String>=vec![];
  if !it.b("documented"){notes.push("needs_evidence".into());} else {documented+=1;}
  if it.num("days_ago")>60.0{notes.push("urgent_deadline".into());}
  if issue=="accessibility"{notes.push("accessibility_priority".into());}
  if issue=="delay"&&delay>=60.0{notes.push("long_delay".into());}
  if issue=="cancelled"{notes.push("cancelled_service".into());}
  let status=if notes.iter().any(|x|x=="urgent_deadline"){"urgent"}else if refund>0.0||issue=="accessibility"{"claim"}else{"watch"};
  s.total+=fare; s.stake+=refund;
  s.items.push(Item{label:it.s("label"),amount:r2(fare),value:r2(refund),status:status.into(),notes});
 }
 s.total=r2(s.total); s.stake=r2(s.stake);
 if s.count>0{s.score=r2(100.0*documented as f64/s.count as f64);}
 s}

pub fn chart_svg() -> String {
    let res = analyze(&demo_items());
    let max = res.items.iter().map(|i| i.value).fold(1.0f64, f64::max);
    let h = 90 + res.items.len() * 44;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"980\" height=\"{}\" viewBox=\"0 0 980 {}\"><rect width=\"100%\" height=\"100%\" fill=\"#0b1120\"/><text x=\"20\" y=\"36\" fill=\"#f1f5f9\" font-size=\"22\" font-family=\"sans-serif\">ARA 1583 — Public Transport Rights</text>", h, h);
    for (idx, i) in res.items.iter().enumerate() {
        let w = (520.0 * i.value / max) as i64; let y = 52 + idx * 44;
        out += &format!("<text x=\"20\" y=\"{}\" fill=\"#e2e8f0\" font-size=\"15\">{}</text><rect x=\"300\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"7\" fill=\"#4ade80\"/><text x=\"{}\" y=\"{}\" fill=\"#e2e8f0\" font-size=\"15\">{:.2}</text>", y + 18, i.label, y, w, 312 + w, y + 18, i.value);
    }
    out + "</svg>\n"
}
pub const PAGE: &str = "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n<title>ARA 1583 — Public Transport Rights</title><style>\n:root{--a:#4ade80;--bg:#070d18;--card:#ffffff14;--tx:#f1f5f9;--mut:#94a3b8}\n*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--a) 28%,transparent),transparent),var(--bg);color:var(--tx)}\n.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}\nh1{margin:0;font-size:clamp(26px,4vw,44px)}h1 span{color:var(--a)}.sub{color:var(--mut);max-width:720px}\n.langs{display:flex;gap:6px}.langs button,.btn{background:var(--card);color:var(--tx);border:1px solid #ffffff2a;border-radius:999px;padding:8px 16px;cursor:pointer;backdrop-filter:blur(8px)}\n.langs button.on{background:var(--a);color:#08111f;font-weight:800}.btn{background:var(--a);color:#08111f;font-weight:800}\n.layout{display:grid;gap:18px;margin-top:20px}@media(max-width:820px){.layout{grid-template-columns:1fr!important}}\n.card{background:var(--card);border:1px solid #ffffff22;border-radius:22px;padding:20px;backdrop-filter:blur(10px)}\n.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-top:18px}\n.stat{background:var(--card);border:1px solid #ffffff1f;border-radius:18px;padding:16px}.stat b{display:block;font-size:30px;color:var(--a)}.stat span{color:var(--mut);font-size:13px}\n.big{font-size:56px;font-weight:900;color:var(--a);text-align:center}\ntextarea{width:100%;min-height:190px;background:#0b1120;color:var(--tx);border:1px solid #ffffff2a;border-radius:14px;padding:12px;font-family:ui-monospace,monospace}\n.item{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;border-bottom:1px solid #ffffff18;padding:11px 2px}\n.pill{background:color-mix(in srgb,var(--a) 22%,transparent);border:1px solid var(--a);border-radius:999px;padding:2px 10px;font-size:12px}\n.note{color:var(--mut);font-size:13px;width:100%}.disc{color:var(--mut);font-size:13px;margin-top:18px}\n.hero{border-radius:18px 18px 4px 4px;border-top:14px solid var(--a);background:linear-gradient(180deg,#12251a,#0b1120)}.pole{width:10px;height:90px;background:var(--a);margin:0 auto;border-radius:5px}.layout{grid-template-columns:300px 1fr}\n</style></head><body><div class=\"wrap\">\n<header><div><h1>ARA 1583 · <span>Public Transport Rights</span></h1><p class=\"sub\" data-i=\"subtitle\"></p><p class=\"note\" data-i=\"local\"></p></div>\n<nav class=\"langs\"><button data-lang=\"en\">EN</button><button data-lang=\"pt\">PT</button><button data-lang=\"es\">ES</button></nav></header>\n<section class=\"layout\"><div class=\"card hero\"><div><p class=\"note\" data-i=\"hero\" style=\"text-align:center\"></p><div class=\"pole\"></div><div class=\"big\" id=\"heroValue\">–</div><p>●—●—●—●</p></div></div>\n<div class=\"card\"><label data-i=\"input\"></label><textarea id=\"input\">{\n \"incidents\": [\n  {\n   \"label\": \"Bus 42 \\u00b7 morning\",\n   \"mode\": \"bus\",\n   \"issue\": \"delay\",\n   \"delay_min\": 75,\n   \"fare\": 5.5,\n   \"documented\": true,\n   \"days_ago\": 3\n  },\n  {\n   \"label\": \"Metro line 2\",\n   \"mode\": \"metro\",\n   \"issue\": \"cancelled\",\n   \"delay_min\": 0,\n   \"fare\": 5.5,\n   \"documented\": true,\n   \"days_ago\": 10\n  },\n  {\n   \"label\": \"Train to airport\",\n   \"mode\": \"train\",\n   \"issue\": \"delay\",\n   \"delay_min\": 140,\n   \"fare\": 18.0,\n   \"documented\": false,\n   \"days_ago\": 45\n  },\n  {\n   \"label\": \"Bus 7 \\u00b7 lift broken\",\n   \"mode\": \"bus\",\n   \"issue\": \"accessibility\",\n   \"delay_min\": 30,\n   \"fare\": 5.5,\n   \"documented\": true,\n   \"days_ago\": 6\n  },\n  {\n   \"label\": \"Metro line 4\",\n   \"mode\": \"metro\",\n   \"issue\": \"overcharge\",\n   \"delay_min\": 0,\n   \"fare\": 11.0,\n   \"documented\": true,\n   \"days_ago\": 2\n  },\n  {\n   \"label\": \"Night bus 900\",\n   \"mode\": \"bus\",\n   \"issue\": \"delay\",\n   \"delay_min\": 25,\n   \"fare\": 5.5,\n   \"documented\": false,\n   \"days_ago\": 90\n  }\n ]\n}</textarea>\n<p><button class=\"btn\" id=\"analyze\" data-i=\"analyze\"></button> <button class=\"btn\" id=\"demo\" data-i=\"demo\" style=\"background:transparent;color:var(--tx)\"></button></p></div></section>\n<section class=\"stats\">\n<div class=\"stat\"><b id=\"sCount\">–</b><span data-i=\"count\"></span></div>\n<div class=\"stat\"><b id=\"sTotal\">–</b><span data-i=\"total\"></span></div>\n<div class=\"stat\"><b id=\"sStake\">–</b><span data-i=\"stake\"></span></div>\n<div class=\"stat\"><b id=\"sScore\">–</b><span data-i=\"score\"></span></div></section>\n<section class=\"card\" style=\"margin-top:18px\"><h2 data-i=\"results\"></h2><div id=\"items\"></div></section>\n<p class=\"disc\" data-i=\"disclaimer\"></p></div>\n<script>\nconst I18N = {\"en\": {\"demo\": \"Demo\", \"analyze\": \"Analyze my data\", \"input\": \"Your data (JSON, stays on this machine)\", \"results\": \"Results\", \"count\": \"Items\", \"status\": \"Status\", \"notes\": \"Notes\", \"local\": \"Local & private · 127.0.0.1 only · no account, no cloud\", \"disclaimer\": \"Educational planning only — not legal advice and not a substitute for a lawyer, consumer-protection body or official source. Rules, deadlines and refund policies vary by contract, provider and jurisdiction; verify before acting.\", \"amount\": \"Amount\", \"value\": \"At stake\", \"ready\": \"Score\", \"subtitle\": \"Plan claims for delays, cancellations and accessibility failures on bus, metro and train.\", \"total\": \"Fares involved\", \"stake\": \"Estimated refund\", \"score\": \"Documented\", \"hero\": \"Bus-stop board\"}, \"pt\": {\"demo\": \"Demonstração\", \"analyze\": \"Analisar meus dados\", \"input\": \"Seus dados (JSON, ficam nesta máquina)\", \"results\": \"Resultados\", \"count\": \"Itens\", \"status\": \"Situação\", \"notes\": \"Observações\", \"local\": \"Local e privado · só 127.0.0.1 · sem conta, sem nuvem\", \"disclaimer\": \"Apenas planejamento educacional — não é aconselhamento jurídico nem substitui advogado, órgão de defesa do consumidor ou fonte oficial. Regras, prazos e políticas de reembolso variam por contrato, fornecedor e jurisdição; verifique antes de agir.\", \"amount\": \"Valor\", \"value\": \"Em jogo\", \"ready\": \"Índice\", \"subtitle\": \"Planeje reclamações por atrasos, cancelamentos e falhas de acessibilidade em ônibus, metrô e trem.\", \"total\": \"Tarifas envolvidas\", \"stake\": \"Reembolso estimado\", \"score\": \"Documentado\", \"hero\": \"Quadro do ponto\"}, \"es\": {\"demo\": \"Demostración\", \"analyze\": \"Analizar mis datos\", \"input\": \"Tus datos (JSON, quedan en esta máquina)\", \"results\": \"Resultados\", \"count\": \"Elementos\", \"status\": \"Estado\", \"notes\": \"Notas\", \"local\": \"Local y privado · solo 127.0.0.1 · sin cuenta, sin nube\", \"disclaimer\": \"Solo planificación educativa: no es asesoramiento legal ni sustituye a un abogado, organismo de defensa del consumidor o fuente oficial. Las reglas, plazos y políticas de reembolso varían según contrato, proveedor y jurisdicción; verifica antes de actuar.\", \"amount\": \"Importe\", \"value\": \"En juego\", \"ready\": \"Índice\", \"subtitle\": \"Planifica reclamaciones por retrasos, cancelaciones y fallos de accesibilidad en autobús, metro y tren.\", \"total\": \"Tarifas implicadas\", \"stake\": \"Reembolso estimado\", \"score\": \"Documentado\", \"hero\": \"Panel de la parada\"}};\nconst NOTE_LABELS = {\"en\": {\"needs_evidence\": \"Keep ticket, photos and timestamps before claiming\", \"urgent_deadline\": \"Old incident — check the claim deadline now\", \"accessibility_priority\": \"Accessibility failure: report to operator and regulator\", \"long_delay\": \"Long delay — ask for refund / alternative transport\", \"cancelled_service\": \"Cancelled service — refund or rebooking is the baseline ask\"}, \"pt\": {\"needs_evidence\": \"Guarde bilhete, fotos e horários antes de reclamar\", \"urgent_deadline\": \"Ocorrência antiga — verifique o prazo de reclamação já\", \"accessibility_priority\": \"Falha de acessibilidade: reporte à operadora e ao regulador\", \"long_delay\": \"Atraso longo — peça reembolso/transporte alternativo\", \"cancelled_service\": \"Serviço cancelado — reembolso ou remarcação é o pedido base\"}, \"es\": {\"needs_evidence\": \"Guarda billete, fotos y horarios antes de reclamar\", \"urgent_deadline\": \"Incidente antiguo: verifica ya el plazo de reclamación\", \"accessibility_priority\": \"Fallo de accesibilidad: repórtalo al operador y al regulador\", \"long_delay\": \"Retraso largo: pide reembolso/transporte alternativo\", \"cancelled_service\": \"Servicio cancelado: reembolso o cambio es la petición base\"}};\nlet lang = localStorage.getItem(\"ara1583-lang\") || \"en\";\nlet last = null;\nfunction money(v){return Number(v).toFixed(2);}\nfunction apply(){document.documentElement.lang = lang===\"pt\"?\"pt-BR\":lang;\n document.querySelectorAll(\"[data-i]\").forEach(el=>{el.textContent=I18N[lang][el.dataset.i]||el.dataset.i;});\n document.querySelectorAll(\"[data-lang]\").forEach(b=>b.classList.toggle(\"on\",b.dataset.lang===lang));\n if(last) render(last);}\ndocument.querySelectorAll(\"[data-lang]\").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem(\"ara1583-lang\",lang);apply();});\nfunction render(d){last=d;\n document.getElementById(\"sCount\").textContent=d.count;\n document.getElementById(\"sTotal\").textContent=money(d.total);\n document.getElementById(\"sStake\").textContent=money(d.stake);\n document.getElementById(\"sScore\").textContent=Math.round(d.score)+\"%\";\n document.getElementById(\"heroValue\").textContent=Math.round(d.score)+\"%\";\n const needle=document.getElementById(\"needle\"); if(needle) needle.style.transform=\"rotate(\"+(-70+d.score*1.4)+\"deg)\";\n document.getElementById(\"items\").innerHTML=d.items.map(it=>\n  '<div class=\"item\"><b>'+it.label+'</b><span>'+I18N[lang].amount+': '+money(it.amount)+'</span><span>'+I18N[lang].value+': '+money(it.value)+'</span><span class=\"pill\">'+it.status+'</span>'+\n  (it.notes&&it.notes.length?'<span class=\"note\">'+it.notes.map(c=>NOTE_LABELS[lang][c]||c).join(\" · \")+'</span>':\"\")+'</div>').join(\"\");}\nasync function loadDemo(){const r=await fetch(\"/api/demo\");render(await r.json());}\ndocument.getElementById(\"demo\").onclick=loadDemo;\ndocument.getElementById(\"analyze\").onclick=async()=>{try{const body=document.getElementById(\"input\").value;\n const r=await fetch(\"/api/plan\",{method:\"POST\",headers:{\"Content-Type\":\"application/json\"},body});\n render(await r.json());}catch(e){alert(String(e));}};\napply(); loadDemo();\n</script></body></html>";
pub const PORT: u16 = 15830;
pub fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind");
    println!("ARA 1583 at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut data: Vec<u8> = vec![]; let mut buf = [0u8; 8192];
            loop { match s.read(&mut buf) { Ok(0) => break, Ok(n) => { data.extend_from_slice(&buf[..n]);
                let txt = String::from_utf8_lossy(&data).to_string();
                if let Some(pos) = txt.find("\r\n\r\n") {
                    let want: usize = txt[..pos].lines()
                        .find(|l| l.to_lowercase().starts_with("content-length:"))
                        .and_then(|l| l.split(':').nth(1)).and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                    if data.len() >= pos + 4 + want { break; } } }
                Err(_) => break } }
            let req = String::from_utf8_lossy(&data).to_string();
            let (code, ct, body) = if req.starts_with("GET / ") {
                (200, "text/html; charset=utf-8", PAGE.to_string())
            } else if req.starts_with("GET /api/health") {
                (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1583\",\"porta\":{}}}", PORT))
            } else if req.starts_with("GET /api/demo") {
                (200, "application/json", analyze(&demo_items()).to_json())
            } else if req.starts_with("POST /api/plan") {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                match parse(body) { Ok(v) => (200, "application/json", analyze(&v.arr("incidents")).to_json()),
                    Err(e) => (400, "application/json", format!("{{\"error\":\"{}\"}}", e)) }
            } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
            let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ct, body.len(), body);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
