pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1755 — Diving Score Calculator</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#34d39933,transparent),#04150e;color:#ecfdf5;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0}.sub{color:#9fd8bf;max-width:640px;line-height:1.55}
.badge{color:#34d399;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:#ecfdf5;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#34d399;color:#052e1f}
.card{background:#0a2a1cb8;border:1px solid #34d39955;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45)}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.3fr 1fr}@media(max-width:820px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:12px;margin-top:16px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px}
.metric b{font-size:clamp(24px,4vw,36px);display:block;color:#34d399;overflow-wrap:anywhere}
.metric span,.fld span{color:#9fd8bf;font-size:13px}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 130px;min-width:0}
input{background:#04150e;border:1px solid #175c3d;color:#ecfdf5;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#34d399;color:#052e1f;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700;color:#34d399}
.chips{display:flex;flex-wrap:wrap;gap:10px}
.chip{background:#34d3991f;border:1px solid #34d39966;border-radius:999px;padding:9px 15px;font-weight:600}
.chip small{color:#9fd8bf;font-weight:500}
footer{color:#9fd8bf;margin-top:22px;font-size:13px}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1755</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid"><section class="card"><h2 data-i18n="calculate"></h2><form id="form"><label class="fld"><span data-i18n="in_dd"></span><input id="f_dd" type="number" step="any" value="3.0"></label><label class="fld"><span data-i18n="in_j1"></span><input id="f_j1" type="number" step="any" value="8.5"></label><label class="fld"><span data-i18n="in_j2"></span><input id="f_j2" type="number" step="any" value="8"></label><label class="fld"><span data-i18n="in_j3"></span><input id="f_j3" type="number" step="any" value="9"></label><label class="fld"><span data-i18n="in_j4"></span><input id="f_j4" type="number" step="any" value="8.5"></label><label class="fld"><span data-i18n="in_j5"></span><input id="f_j5" type="number" step="any" value="7.5"></label><label class="fld"><span data-i18n="in_j6"></span><input id="f_j6" type="number" step="any" value="8"></label><label class="fld"><span data-i18n="in_j7"></span><input id="f_j7" type="number" step="any" value="8.5"></label><button class="go" type="submit" data-i18n="calculate"></button></form><h3 data-i18n="result"></h3><div id="rows"></div><p class="sub" data-i18n="note"></p></section><section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div><div class="metrics" id="metrics"></div></section></div><section class="card" style="margin-top:18px"><h2 data-i18n="items"></h2><div class="chips" id="chips"></div></section>
<footer>ARA 1755 · 127.0.0.1:17550 · EN / PT / ES</footer></div>
<script>
const I18N = {"en": {"title": "Diving Score Calculator", "subtitle": "Degree of difficulty and seven judges along the board arc — local and private.", "hero": "Diving board arc — judges' scores", "calculate": "Score the dive", "result": "Score summary", "items": "Judges panel", "note": "Seven-judge panel: the two highest and two lowest marks are dropped, the middle three are summed and multiplied by the degree of difficulty (DD).", "in_dd": "Degree of difficulty (DD)", "in_j1": "Judge 1", "in_j2": "Judge 2", "in_j3": "Judge 3", "in_j4": "Judge 4", "in_j5": "Judge 5", "in_j6": "Judge 6", "in_j7": "Judge 7", "m_total": "Dive total", "m_kept_sum": "Kept marks sum", "m_kept_avg": "Kept average", "m_dd": "DD", "r_dropped_high": "Dropped high marks", "r_dropped_low": "Dropped low marks", "r_spread": "Panel spread", "r_rating": "Rating", "rec_excellent": "Excellent — final-round territory", "rec_strong": "Strong — clean entry, minor deductions", "rec_solid": "Solid — visible deductions to clean up", "rec_rough": "Rough — revisit basics before raising DD", "it_judge1": "Judge 1", "it_judge2": "Judge 2", "it_judge3": "Judge 3", "it_judge4": "Judge 4", "it_judge5": "Judge 5", "it_judge6": "Judge 6", "it_judge7": "Judge 7"}, "pt": {"title": "Calculadora de Nota de Saltos Ornamentais", "subtitle": "Grau de dificuldade e sete juízes ao longo do arco da plataforma — local e privado.", "hero": "Arco da plataforma — notas dos juízes", "calculate": "Pontuar o salto", "result": "Resumo da nota", "items": "Painel de juízes", "note": "Painel de sete juízes: as duas maiores e as duas menores notas são descartadas, as três do meio são somadas e multiplicadas pelo grau de dificuldade (DD).", "in_dd": "Grau de dificuldade (DD)", "in_j1": "Juiz 1", "in_j2": "Juiz 2", "in_j3": "Juiz 3", "in_j4": "Juiz 4", "in_j5": "Juiz 5", "in_j6": "Juiz 6", "in_j7": "Juiz 7", "m_total": "Total do salto", "m_kept_sum": "Soma das notas mantidas", "m_kept_avg": "Média mantida", "m_dd": "DD", "r_dropped_high": "Maiores notas descartadas", "r_dropped_low": "Menores notas descartadas", "r_spread": "Dispersão do painel", "r_rating": "Avaliação", "rec_excellent": "Excelente — território de final", "rec_strong": "Forte — entrada limpa, deduções menores", "rec_solid": "Sólido — deduções visíveis para limpar", "rec_rough": "Áspero — revise a base antes de subir o DD", "it_judge1": "Juiz 1", "it_judge2": "Juiz 2", "it_judge3": "Juiz 3", "it_judge4": "Juiz 4", "it_judge5": "Juiz 5", "it_judge6": "Juiz 6", "it_judge7": "Juiz 7"}, "es": {"title": "Calculadora de Nota de Saltos Ornamentales", "subtitle": "Grado de dificultad y siete jueces a lo largo del arco de la plataforma — local y privado.", "hero": "Arco de la plataforma — notas de los jueces", "calculate": "Puntuar el salto", "result": "Resumen de la nota", "items": "Panel de jueces", "note": "Panel de siete jueces: se descartan las dos notas más altas y las dos más bajas, las tres del medio se suman y se multiplican por el grado de dificultad (DD).", "in_dd": "Grado de dificultad (DD)", "in_j1": "Juez 1", "in_j2": "Juez 2", "in_j3": "Juez 3", "in_j4": "Juez 4", "in_j5": "Juez 5", "in_j6": "Juez 6", "in_j7": "Juez 7", "m_total": "Total del salto", "m_kept_sum": "Suma de notas mantenidas", "m_kept_avg": "Media mantenida", "m_dd": "DD", "r_dropped_high": "Notas altas descartadas", "r_dropped_low": "Notas bajas descartadas", "r_spread": "Dispersión del panel", "r_rating": "Evaluación", "rec_excellent": "Excelente — territorio de final", "rec_strong": "Fuerte — entrada limpia, deducciones menores", "rec_solid": "Sólido — deducciones visibles por limpiar", "rec_rough": "Áspero — revisa la base antes de subir el DD", "it_judge1": "Juez 1", "it_judge2": "Juez 2", "it_judge3": "Juez 3", "it_judge4": "Juez 4", "it_judge5": "Juez 5", "it_judge6": "Juez 6", "it_judge7": "Juez 7"}};
const FIELDS = ["dd", "j1", "j2", "j3", "j4", "j5", "j6", "j7"];
let lang = localStorage.getItem("ara1755-lang") || "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1755-lang", lang); applyLang();
});
function hero(d){const v=d.hero.values;let s='<svg viewBox="0 0 700 360"><rect x="40" y="70" width="230" height="14" rx="7" fill="#34d399"/><rect x="70" y="84" width="18" height="180" fill="#9fd8bf" opacity=".6"/><path d="M268 76 Q470 110 500 300" fill="none" stroke="#ecfdf5" stroke-width="4" stroke-dasharray="3 10" stroke-linecap="round"/><circle cx="500" cy="300" r="13" fill="#34d399"/><path d="M30 318 Q80 302 130 318 T230 318 T330 318 T430 318 T530 318 T670 318" fill="none" stroke="#34d399" stroke-width="7" stroke-linecap="round" opacity=".8"/>';
 v.forEach((x,i)=>{const px=90+i*82,h=x*16;s+='<rect x="'+px+'" y="'+(300-h)+'" width="46" height="'+h+'" rx="9" fill="#34d399" opacity="'+(0.3+0.09*i)+'"/><text x="'+(px+23)+'" y="'+(288-h)+'" fill="#ecfdf5" font-size="14" font-weight="800" text-anchor="middle">'+x.toFixed(1)+'</text>';});
 return s+'</svg>';}
function render(d){
  last = d;
  document.getElementById("hero").innerHTML = hero(d);
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${m.v}</b><span>${t("m_"+m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    `<tr><td>${t("r_"+r.k)}</td><td>${String(r.v).startsWith("@")?t(String(r.v).slice(1)):r.v}</td></tr>`).join("") + "</table>";
  document.getElementById("chips").innerHTML = d.items.map((s,i) =>
    `<span class="chip">${i+1}. ${t("it_"+s.k)} <small>· ${s.detail}</small></span>`).join("");
}
async function load(){ const r = await fetch("/api/demo"); render(await r.json()); }
document.getElementById("form").onsubmit = async e => {
  e.preventDefault();
  const body = {}; FIELDS.forEach(f => body[f] = parseFloat(document.getElementById("f_"+f).value));
  const r = await fetch("/api/score", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)});
  render(await r.json());
};
applyLang(); load();
</script></body></html>
"####;

use crate::nucleo::{build, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1755\",\"porta\":17550}".to_string() }

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/score") => (200, "application/json", report_json(&build(parse_input(body)))),
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17550")?;
    println!("ARA 1755 Diving Score Calculator at http://127.0.0.1:17550");
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let got = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..got]).to_string();
                let mut parts = req.split_whitespace();
                let method = parts.next().unwrap_or("GET").to_string();
                let path = parts.next().unwrap_or("/").split('?').next().unwrap_or("/").to_string();
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
                let (code, ctype, payload) = handle(&method, &path, &body);
                let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code, ctype, payload.len(), payload);
                let _ = s.write_all(resp.as_bytes());
            });
        }
    }
    Ok(())
}
