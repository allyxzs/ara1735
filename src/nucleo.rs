//! Baseball Scorebook core: deterministic heuristics, standard library only.
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 { v.max(lo).min(hi) }
pub fn absf(v: f64) -> f64 { v.abs() }
pub fn maxf(a: f64, b: f64) -> f64 { a.max(b) }
pub fn minf(a: f64, b: f64) -> f64 { a.min(b) }
#[derive(Clone, Copy, Debug)]
pub struct Input {
    pub hits: f64,
    pub at_bats: f64,
    pub walks: f64,
    pub strikeouts: f64,
    pub pitches: f64,
    pub strikes: f64,
    pub runs: f64,
}
#[derive(Clone, Debug)]
pub struct Report {
    pub metrics: Vec<(&'static str, String, f64)>,
    pub score: f64,
    pub recommendation: &'static str,
    pub chips: Vec<&'static str>,
}
fn fmt(v: f64, dec: usize, suf: &str) -> String { format!("{:.dec$}{}", v, suf, dec = dec) }
pub fn analyze(inp: Input) -> Report {
    let hits = clamp(inp.hits, 0.0, 20.0);
    let at_bats = clamp(inp.at_bats, 1.0, 45.0);
    let walks = clamp(inp.walks, 0.0, 12.0);
    let strikeouts = clamp(inp.strikeouts, 0.0, 20.0);
    let pitches = clamp(inp.pitches, 0.0, 180.0);
    let strikes = clamp(inp.strikes, 0.0, 180.0);
    let runs = clamp(inp.runs, 0.0, 20.0);
    let batting_avg = clamp(hits/maxf(at_bats,1.0)*1000.0,0.0,1000.0);
    let on_base = clamp((hits+walks)/maxf(at_bats+walks,1.0)*1000.0,0.0,1000.0);
    let strike_pct = clamp(strikes/maxf(pitches,1.0)*100.0,0.0,100.0);
    let contact = clamp(100.0-strikeouts*4.0,0.0,100.0);
    let score = clamp(batting_avg*0.08+on_base*0.05+strike_pct*0.30+contact*0.15+runs*1.0,0.0,100.0);
    let recommendation = if strikeouts >= 12.0 { "rec_warn" }
        else if score >= 72.0 { "rec_high" }
        else if score >= 50.0 { "rec_mid" } else { "rec_low" };
    Report { metrics: vec![("batting_avg", fmt(batting_avg, 0, ""), batting_avg), ("on_base", fmt(on_base, 0, ""), on_base), ("strike_pct", fmt(strike_pct, 0, "%"), strike_pct), ("contact", fmt(contact, 0, ""), contact)], score, recommendation, chips: vec!["leadoff", "sac_bunt", "hit_run", "bullpen", "pitch_mix"] }
}
pub fn demo_input() -> Input { Input { hits: 9.0, at_bats: 32.0, walks: 4.0, strikeouts: 7.0, pitches: 132.0, strikes: 86.0, runs: 5.0 } }
fn num_after(text: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = text.find(&pat)? + pat.len();
    let rest = &text[i..];
    let colon = rest.find(':')?;
    let t = rest[colon + 1..].trim_start();
    let end = t.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(t.len());
    t[..end].parse::<f64>().ok()
}
pub fn parse_input(text: &str) -> Input {
    let d = demo_input();
    Input { hits: num_after(text, "hits").unwrap_or(d.hits), at_bats: num_after(text, "at_bats").unwrap_or(d.at_bats), walks: num_after(text, "walks").unwrap_or(d.walks), strikeouts: num_after(text, "strikeouts").unwrap_or(d.strikeouts), pitches: num_after(text, "pitches").unwrap_or(d.pitches), strikes: num_after(text, "strikes").unwrap_or(d.strikes), runs: num_after(text, "runs").unwrap_or(d.runs) }
}
pub fn rec_text(lang: &str, key: &str) -> &'static str {
    match (lang, key) {
        ("en", "rec_high") => "Lineup is raking — keep the book, enjoy the rally",
        ("en", "rec_mid") => "Competitive book — one big inning swings it",
        ("en", "rec_low") => "Quiet bats — small ball and patience",
        ("en", "rec_warn") => "Strikeouts piling up — shorten the swing with two strikes",
        ("pt", "rec_high") => "A ordem está batendo forte — mantenha o livro e aproveite o rally",
        ("pt", "rec_mid") => "Livro competitivo — uma entrada grande vira tudo",
        ("pt", "rec_low") => "Tacos quietos — jogo pequeno e paciência",
        ("pt", "rec_warn") => "Strikeouts se acumulando — encurte o swing com dois strikes",
        ("es", "rec_high") => "La alineación está bateando fuerte — mantén el libro y disfruta el rally",
        ("es", "rec_mid") => "Libro competitivo — una entrada grande lo gira todo",
        ("es", "rec_low") => "Bates quietos — juego pequeño y paciencia",
        ("es", "rec_warn") => "Ponches acumulándose — acorta el swing con dos strikes",
        _ => "",
    }
}
pub fn title_text(lang: &str) -> &'static str {
    match lang {
        "en" => "Baseball Scorebook",
        "pt" => "Livro de Pontuação de Beisebol",
        "es" => "Libro de Anotación de Béisbol",
        _ => "Baseball Scorebook",
    }
}
pub fn metric_label(lang: &str, key: &str) -> &'static str {
    match (lang, key) {
        ("en", "batting_avg") => "Batting average (×1000)",
        ("en", "on_base") => "On-base sketch (×1000)",
        ("en", "strike_pct") => "Strike percentage",
        ("en", "contact") => "Contact index",
        ("pt", "batting_avg") => "Média de rebatida (×1000)",
        ("pt", "on_base") => "Esboço de on-base (×1000)",
        ("pt", "strike_pct") => "Percentual de strikes",
        ("pt", "contact") => "Índice de contato",
        ("es", "batting_avg") => "Promedio de bateo (×1000)",
        ("es", "on_base") => "Boceto de on-base (×1000)",
        ("es", "strike_pct") => "Porcentaje de strikes",
        ("es", "contact") => "Índice de contacto",
        _ => "",
    }
}

pub fn report_json(r: &Report) -> String {
    let metrics: Vec<String> = r.metrics.iter()
        .map(|(k, v, raw)| format!("{{\"k\":\"{}\",\"v\":\"{}\",\"raw\":{:.4}}}", k, v, raw)).collect();
    let values: Vec<String> = r.metrics.iter().map(|(_, _, raw)| format!("{:.2}", raw)).collect();
    let labels: Vec<String> = r.metrics.iter().map(|(k, _, _)| format!("\"{}\"", k)).collect();
    let chips: Vec<String> = r.chips.iter().map(|c| format!("\"{}\"", c)).collect();
    format!("{{\"metrics\":[{}],\"rows\":[{{\"k\":\"score\",\"v\":\"{:.1}\"}},{{\"k\":\"recommendation\",\"v\":\"@{}\"}}],\"chips\":[{}],\"hero\":{{\"values\":[{}],\"labels\":[{}]}},\"score\":{:.4}}}",
        metrics.join(","), r.score, r.recommendation, chips.join(","), values.join(","), labels.join(","), r.score)
}
pub fn demo_json() -> String { report_json(&analyze(demo_input())) }
