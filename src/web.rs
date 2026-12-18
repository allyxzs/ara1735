pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1735 — Baseball Scorebook</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#34d39933,transparent),#06150f;color:#f4f7f5;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:28px 18px 48px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(27px,5vw,45px);margin:4px 0;line-height:1.08}.sub{color:#9fd8c0;max-width:650px;line-height:1.5}
.badge{color:#34d399;font-weight:800;letter-spacing:.18em}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.06);padding:5px;border-radius:999px;backdrop-filter:blur(10px);flex-wrap:wrap}
.langs button{border:0;background:transparent;color:#f4f7f5;padding:8px 16px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#34d399;color:#101418}
.card{background:#0b2a1ed9;border:1px solid #34d39955;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.45);min-width:0}
.grid{display:grid;gap:18px;margin-top:20px;grid-template-columns:1.2fr 1fr}@media(max-width:840px){.grid{grid-template-columns:1fr}}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(128px,1fr));gap:12px}
.metric{background:rgba(255,255,255,.05);border-radius:18px;padding:16px;min-width:0}
.metric b{font-size:clamp(23px,4vw,35px);display:block;color:#34d399;overflow-wrap:anywhere}
.metric span,.fld span{color:#9fd8c0;font-size:13px;line-height:1.35}
.fld{display:flex;flex-direction:column;gap:6px;flex:1 1 150px;min-width:0}
input{background:#06150f;border:1px solid #34d39966;color:#f4f7f5;border-radius:12px;padding:12px;font-size:16px;width:100%}
form{display:flex;flex-wrap:wrap;gap:12px;align-items:end}
button.go{background:#34d399;color:#101418;border:0;border-radius:999px;padding:13px 26px;font-weight:800;cursor:pointer;flex:1 1 180px}
table{width:100%;border-collapse:collapse}td{padding:9px 6px;border-bottom:1px solid rgba(255,255,255,.08);overflow-wrap:anywhere}
td:last-child{text-align:right;font-weight:700}
.chips{display:flex;flex-wrap:wrap;gap:10px}
.chip{background:#34d3991f;border:1px solid #34d39966;border-radius:999px;padding:9px 15px;font-weight:600}
footer{color:#9fd8c0;margin-top:22px;font-size:13px;line-height:1.5}
svg{width:100%;height:auto;display:block}
</style></head><body><div class="wrap">
<header><div><div class="badge">ARA 1735</div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card"><h2 data-i18n="hero"></h2><div id="hero"></div>
<div class="metrics" id="metrics" style="margin-top:16px"></div></section>
<section class="card"><h2 data-i18n="calculate"></h2>
<form id="form"><label class="fld"><span data-i18n="in_hits"></span><input id="f_hits" type="number" step="any" min="0" max="20" value="9"></label><label class="fld"><span data-i18n="in_at_bats"></span><input id="f_at_bats" type="number" step="any" min="1" max="45" value="32"></label><label class="fld"><span data-i18n="in_walks"></span><input id="f_walks" type="number" step="any" min="0" max="12" value="4"></label><label class="fld"><span data-i18n="in_strikeouts"></span><input id="f_strikeouts" type="number" step="any" min="0" max="20" value="7"></label><label class="fld"><span data-i18n="in_pitches"></span><input id="f_pitches" type="number" step="any" min="0" max="180" value="132"></label><label class="fld"><span data-i18n="in_strikes"></span><input id="f_strikes" type="number" step="any" min="0" max="180" value="86"></label><label class="fld"><span data-i18n="in_runs"></span><input id="f_runs" type="number" step="any" min="0" max="20" value="5"></label><button class="go" type="submit" data-i18n="calculate"></button></form>
<h3 data-i18n="result"></h3><div id="rows"></div>
<p class="sub" data-i18n="note"></p></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="plan"></h2><div class="chips" id="chips"></div></section>
<footer data-i18n="footer"></footer></div>
<script>
const I18N = {"en": {"title": "Baseball Scorebook", "subtitle": "Scorekeeping and pitch log for the diamond — local and private.", "hero": "The diamond, in pencil", "calculate": "Score the game", "result": "Scorebook reading", "plan": "Scorebook notes", "note": "Averages use the classic formulas; on-base here omits hit-by-pitch and sacrifice flies, so treat it as a close sketch.", "rec_high": "Lineup is raking — keep the book, enjoy the rally", "rec_mid": "Competitive book — one big inning swings it", "rec_low": "Quiet bats — small ball and patience", "rec_warn": "Strikeouts piling up — shorten the swing with two strikes", "score_label": "Board score /100", "recommendation": "Recommendation", "footer": "ARA 1735 · runs only on 127.0.0.1:17350 · no data leaves this machine", "in_hits": "Team hits", "in_at_bats": "At-bats", "in_walks": "Walks drawn", "in_strikeouts": "Strikeouts", "in_pitches": "Pitches thrown", "in_strikes": "Strikes thrown", "in_runs": "Runs scored", "m_batting_avg": "Batting average (×1000)", "m_on_base": "On-base sketch (×1000)", "m_strike_pct": "Strike percentage", "m_contact": "Contact index", "r_score": "Overall score /100", "r_recommendation": "Recommendation", "chip_leadoff": "Lead-off walk scores", "chip_sac_bunt": "Sacrifice bunt", "chip_hit_run": "Hit-and-run", "chip_bullpen": "Bullpen warm in the 7th", "chip_pitch_mix": "Pitch mix: fastball early"}, "pt": {"title": "Livro de Pontuação de Beisebol", "subtitle": "Anotação e registro de arremessos para o diamante — local e privado.", "hero": "O diamante, a lápis", "calculate": "Anotar o jogo", "result": "Leitura do livro", "plan": "Notas do livro", "note": "As médias usam as fórmulas clássicas; o on-base aqui omite boladas e sacrifícios, então trate como esboço próximo.", "rec_high": "A ordem está batendo forte — mantenha o livro e aproveite o rally", "rec_mid": "Livro competitivo — uma entrada grande vira tudo", "rec_low": "Tacos quietos — jogo pequeno e paciência", "rec_warn": "Strikeouts se acumulando — encurte o swing com dois strikes", "score_label": "Índice do quadro /100", "recommendation": "Recomendação", "footer": "ARA 1735 · roda só em 127.0.0.1:17350 · nenhum dado sai desta máquina", "in_hits": "Rebatidas do time", "in_at_bats": "Vezes ao taco", "in_walks": "Walks conquistados", "in_strikeouts": "Strikeouts", "in_pitches": "Arremessos lançados", "in_strikes": "Strikes lançados", "in_runs": "Corridas marcadas", "m_batting_avg": "Média de rebatida (×1000)", "m_on_base": "Esboço de on-base (×1000)", "m_strike_pct": "Percentual de strikes", "m_contact": "Índice de contato", "r_score": "Índice geral /100", "r_recommendation": "Recomendação", "chip_leadoff": "Walk do primeiro rebatedor pontua", "chip_sac_bunt": "Bunt de sacrifício", "chip_hit_run": "Hit-and-run", "chip_bullpen": "Bullpen aquecendo na 7ª", "chip_pitch_mix": "Mistura: fastball cedo"}, "es": {"title": "Libro de Anotación de Béisbol", "subtitle": "Anotación y registro de lanzamientos para el diamante — local y privado.", "hero": "El diamante, a lápiz", "calculate": "Anotar el partido", "result": "Lectura del libro", "plan": "Notas del libro", "note": "Los promedios usan las fórmulas clásicas; el on-base aquí omite golpeados y sacrificios, trátalo como boceto cercano.", "rec_high": "La alineación está bateando fuerte — mantén el libro y disfruta el rally", "rec_mid": "Libro competitivo — una entrada grande lo gira todo", "rec_low": "Bates quietos — juego pequeño y paciencia", "rec_warn": "Ponches acumulándose — acorta el swing con dos strikes", "score_label": "Índice del tablero /100", "recommendation": "Recomendación", "footer": "ARA 1735 · corre solo en 127.0.0.1:17350 · ningún dato sale de esta máquina", "in_hits": "Hits del equipo", "in_at_bats": "Turnos al bate", "in_walks": "Bases por bolas", "in_strikeouts": "Ponches", "in_pitches": "Lanzamientos", "in_strikes": "Strikes lanzados", "in_runs": "Carreras anotadas", "m_batting_avg": "Promedio de bateo (×1000)", "m_on_base": "Boceto de on-base (×1000)", "m_strike_pct": "Porcentaje de strikes", "m_contact": "Índice de contacto", "r_score": "Índice general /100", "r_recommendation": "Recomendación", "chip_leadoff": "Base por bolas inicial anota", "chip_sac_bunt": "Toque de sacrificio", "chip_hit_run": "Hit-and-run", "chip_bullpen": "Bullpen calentando en la 7ª", "chip_pitch_mix": "Mezcla: recta temprano"}};
const FIELDS = ["hits", "at_bats", "walks", "strikeouts", "pitches", "strikes", "runs"];
let lang = localStorage.getItem("ara1735-lang") || "en";
if (!I18N[lang]) lang = "en";
let last = null;
function t(k){ return (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k; }
function applyLang(){
  document.documentElement.lang = lang === "pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(el => el.textContent = t(el.dataset.i18n));
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === lang));
  if (last) render(last);
}
document.querySelectorAll(".langs button").forEach(b => b.onclick = () => {
  lang = b.dataset.lang; localStorage.setItem("ara1735-lang", lang); applyLang();
});
function heroSvg(d){ const A='#34d399';let s=`<svg viewBox="0 0 700 400" role="img"><path d="M350 55 L575 200 L350 345 L125 200 Z" fill="rgba(52,211,153,.08)" stroke="${A}" stroke-width="3"/><path d="M350 120 L480 200 L350 285 L220 200 Z" fill="none" stroke="${A}" stroke-dasharray="7 7" opacity=".6"/>`;
const bases=[[350,345,'H'],[575,200,'1'],[350,55,'2'],[125,200,'3']];
bases.forEach(b=>{s+=`<rect x="${b[0]-17}" y="${b[1]-17}" width="34" height="34" rx="6" transform="rotate(45 ${b[0]} ${b[1]})" fill="rgba(52,211,153,.35)" stroke="${A}" stroke-width="2"/><text x="${b[0]}" y="${b[1]+6}" fill="#ecfdf5" font-size="16" font-weight="800" text-anchor="middle">${b[2]}</text>`;});
s+=`<circle cx="350" cy="205" r="26" fill="rgba(52,211,153,.25)" stroke="${A}" stroke-width="2"/><text x="350" y="211" fill="#ecfdf5" font-size="14" font-weight="800" text-anchor="middle">P</text>`;
[[300,150],[410,140],[455,245],[265,260],[350,95]].forEach(p=>{s+=`<circle cx="${p[0]}" cy="${p[1]}" r="6" fill="${A}"/>`;});
s+=`<text x="350" y="390" fill="${A}" font-size="20" font-weight="800" text-anchor="middle">${d.score.toFixed(0)} / 100</text></svg>`;return s; }
function render(d){
  last = d;
  document.getElementById("metrics").innerHTML = d.metrics.map(m =>
    `<div class="metric"><b>${m.v}</b><span>${t("m_"+m.k)}</span></div>`).join("");
  document.getElementById("rows").innerHTML = "<table>" + d.rows.map(r =>
    `<tr><td>${t("r_"+r.k)}</td><td>${String(r.v).startsWith("@")?t(String(r.v).slice(1)):r.v}</td></tr>`).join("") + "</table>";
  document.getElementById("chips").innerHTML = d.chips.map(c =>
    `<span class="chip">${t("chip_"+c)}</span>`).join("");
  document.getElementById("hero").innerHTML = heroSvg(d);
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

use crate::nucleo::{analyze, demo_json, parse_input, report_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub fn health_json() -> String { "{\"ok\":true,\"agente\":\"ara1735\",\"porta\":17350}".to_string() }

pub fn handle(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", health_json()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/score") => (200, "application/json", report_json(&analyze(parse_input(body)))),
        _ => (404, "application/json", "{\"error\":\"not found\"}".to_string()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:17350")?;
    println!("ARA 1735 Baseball Scorebook at http://127.0.0.1:17350");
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
