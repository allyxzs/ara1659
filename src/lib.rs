//! Core of ARA 1659 Sleep Science Tracker — standard library only, no external crates.

pub const PORT: u16 = 16590;
pub const VERSION: &str = "1.0.0";
pub const KEYS: [&str; 3] = ["bedtime_hour", "wake_hour", "quality_1_5"];
pub const DEMO: [f64; 3] = [23.17, 6.67, 4.0];
pub const METRIC_LABELS: [&str; 3] = ["Sleep duration (h)", "90-min cycles", "Sleep debt vs 8 h (h)"];
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Sleep Science Tracker</title>
<style>
:root{--accent:#f87171;color-scheme:dark}
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;color:#f1f5f9;
background:radial-gradient(900px 500px at 85% -10%,color-mix(in srgb,var(--accent) 32%,transparent),transparent),linear-gradient(150deg,#070b14,#0d1322 55%,#111827);min-height:100vh}
main{max-width:1120px;margin:0 auto;padding:26px 18px 44px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(1.7rem,4.5vw,3rem);margin:.1em 0;line-height:1.05;overflow-wrap:anywhere}
.sub{color:#cbd5e1;max-width:62ch}.slogan{color:var(--accent);font-weight:800}
.langs{display:flex;gap:6px;flex-wrap:wrap}.langs button,.actions button{border:1px solid #334155;background:#ffffff14;color:#f1f5f9;
border-radius:999px;padding:9px 16px;font-weight:750;cursor:pointer;backdrop-filter:blur(8px)}
.langs button[aria-pressed="true"],.actions button.primary{background:var(--accent);color:#0b1020;border-color:transparent}
.layout{display:grid;grid-template-columns:minmax(280px,1.05fr) minmax(300px,1fr);gap:18px}
.card{position:relative;background:#ffffff10;border:1px solid #ffffff22;border-radius:24px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0007;margin-top:18px}
.hero{position:relative;min-height:260px}
label{display:block;margin:14px 0;color:#cbd5e1;font-weight:650}label span{display:block;margin-bottom:6px}
input{width:100%;padding:13px 14px;border-radius:14px;border:1px solid #334155;background:#0b1120;color:#fff;font-size:1.05rem}
.actions{display:flex;gap:10px;flex-wrap:wrap;margin-top:18px}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:12px;margin-top:16px}
.metric{background:#0b1120aa;border:1px solid #ffffff1c;border-radius:18px;padding:16px;min-width:0}
.metric span{color:#94a3b8;display:block;overflow-wrap:anywhere}.metric strong{font-size:1.65rem;display:block;margin-top:6px;color:var(--accent)}
.score{font-size:clamp(3rem,9vw,5.2rem);font-weight:900;line-height:1;color:var(--accent)}
.bar{height:14px;border-radius:999px;background:#1e293b;overflow:hidden;margin:14px 0}.bar i{display:block;height:100%;width:0;background:linear-gradient(90deg,var(--accent),#fff);transition:width .45s}
.small{color:#94a3b8}.warn{border-left:4px solid var(--accent);padding-left:12px;color:#e2e8f0}
@media(max-width:760px){.layout{grid-template-columns:1fr}.hero-card{order:0}main{padding:18px 12px 34px}}
.wheel{display:grid;place-items:center}.wheel-ring{width:min(300px,70vw);aspect-ratio:1;border-radius:50%;background:conic-gradient(from 210deg,var(--accent) 0 38%,#1e293b 38% 72%,#fbbf24 72% 80%,#1e293b 80%);mask:radial-gradient(circle,transparent 58%,#000 59%);-webkit-mask:radial-gradient(circle,transparent 58%,#000 59%)}.wheel-core{position:absolute;font-size:3rem;font-weight:800}
</style></head><body><main>
<header><div><div class="slogan" data-i18n="slogan"></div><h1 data-i18n="title"></h1>
<p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language">
<button data-lang="en" aria-pressed="true">EN</button><button data-lang="pt" aria-pressed="false">PT</button><button data-lang="es" aria-pressed="false">ES</button>
</nav></header>
<div class="layout">
<section class="card hero-card"><div class="hero wheel" aria-hidden="true"><div class="wheel-ring"></div><div class="wheel-core" id="heroCore">8h</div></div><p class="small">ARA 1659 · 127.0.0.1:16590</p></section>
<section class="card"><h2 data-i18n="inputs"></h2><label><span data-i18n="in0"></span><input id="in0" type="number" step="any" value="23.17"></label>
<label><span data-i18n="in1"></span><input id="in1" type="number" step="any" value="6.67"></label>
<label><span data-i18n="in2"></span><input id="in2" type="number" step="any" value="4"></label>
<div class="actions"><button class="primary" id="run" data-i18n="run"></button>
<button id="demoBtn" data-i18n="demo"></button></div></section>
</div>
<section class="card"><h2 data-i18n="result"></h2>
<div class="score" id="score">-</div><div class="small"><span data-i18n="score"></span> · <span data-i18n="verdict"></span>: <strong id="verdict">-</strong></div>
<div class="bar"><i id="barFill"></i></div>
<div class="metrics"><div class="metric"><span data-i18n="m0"></span><strong id="m0">-</strong></div>
<div class="metric"><span data-i18n="m1"></span><strong id="m1">-</strong></div>
<div class="metric"><span data-i18n="m2"></span><strong id="m2">-</strong></div></div>
<p class="warn" data-i18n="disclaimer"></p><p class="small" data-i18n="privacy"></p></section>
</main>
<script>
const I18N={"en": {"run": "Analyze", "demo": "Load demo", "result": "Result", "score": "Score", "low": "Needs attention", "mid": "Reasonable", "high": "Strong", "privacy": "Local and private: runs only on 127.0.0.1, no cloud, no telemetry, zero dependencies.", "inputs": "Your inputs", "verdict": "Reading", "title": "Sleep Science Tracker", "subtitle": "Sleep cycles and circadian rhythm, on your machine only", "slogan": "Your night, drawn as a circadian wheel.", "in0": "Bedtime (hour, 0-24)", "in1": "Wake time (hour, 0-24)", "in2": "Sleep quality (1-5)", "m0": "Sleep duration (h)", "m1": "90-min cycles", "m2": "Sleep debt vs 8 h (h)", "disclaimer": "Educational sleep arithmetic, not medical advice; persistent sleep problems deserve a clinician."}, "pt": {"run": "Analisar", "demo": "Carregar demo", "result": "Resultado", "score": "Pontuação", "low": "Precisa de atenção", "mid": "Razoável", "high": "Forte", "privacy": "Local e privado: roda só em 127.0.0.1, sem nuvem, sem telemetria, zero dependências.", "inputs": "Suas entradas", "verdict": "Leitura", "title": "Monitor de Ciência do Sono", "subtitle": "Ciclos de sono e ritmo circadiano, só na sua máquina", "slogan": "Sua noite, desenhada como roda circadiana.", "in0": "Hora de dormir (0-24)", "in1": "Hora de acordar (0-24)", "in2": "Qualidade do sono (1-5)", "m0": "Duração do sono (h)", "m1": "Ciclos de 90 min", "m2": "Débito vs 8 h (h)", "disclaimer": "Aritmética educativa do sono, não é orientação médica; problemas persistentes merecem um clínico."}, "es": {"run": "Analizar", "demo": "Cargar demo", "result": "Resultado", "score": "Puntuación", "low": "Necesita atención", "mid": "Razonable", "high": "Fuerte", "privacy": "Local y privado: funciona solo en 127.0.0.1, sin nube, sin telemetría, cero dependencias.", "inputs": "Tus entradas", "verdict": "Lectura", "title": "Monitor de Ciencia del Sueño", "subtitle": "Ciclos de sueño y ritmo circadiano, solo en tu máquina", "slogan": "Tu noche, dibujada como rueda circadiana.", "in0": "Hora de dormir (0-24)", "in1": "Hora de despertar (0-24)", "in2": "Calidad del sueño (1-5)", "m0": "Duración del sueño (h)", "m1": "Ciclos de 90 min", "m2": "Deuda vs 8 h (h)", "disclaimer": "Aritmética educativa del sueño, no es consejo médico; los problemas persistentes merecen un clínico."}};
const KEYS=["bedtime_hour", "wake_hour", "quality_1_5"], DEMO=[23.17, 6.67, 4];
let lang=localStorage.getItem("ara1659-lang")||"en";
if(!I18N[lang])lang="en";
let last={"metrics": [7.5, 5.0, 0.5], "score": 98.0};
function verdictKey(s){return s>=70?"high":(s>=40?"mid":"low")}
function render(r){last=r;document.getElementById("score").textContent=r.score.toFixed(1);
document.getElementById("barFill").style.width=Math.max(0,Math.min(100,r.score))+"%";
r.metrics.forEach((v,i)=>{document.getElementById("m"+i).textContent=v.toFixed(2)});
document.getElementById("verdict").textContent=I18N[lang][verdictKey(r.score)];}
function apply(l){lang=l;document.documentElement.lang=(l==="pt"?"pt-BR":l);
localStorage.setItem("ara1659-lang",l);
document.querySelectorAll("[data-i18n]").forEach(e=>{e.textContent=I18N[l][e.dataset.i18n]||e.dataset.i18n});
document.querySelectorAll("[data-lang]").forEach(b=>b.setAttribute("aria-pressed",String(b.dataset.lang===l)));
render(last);}
document.querySelectorAll("[data-lang]").forEach(b=>b.addEventListener("click",()=>apply(b.dataset.lang)));
async function analyze(){const payload={};KEYS.forEach((k,i)=>payload[k]=parseFloat(document.getElementById("in"+i).value));
const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload)});
render(await r.json());}
document.getElementById("run").addEventListener("click",analyze);
document.getElementById("demoBtn").addEventListener("click",async()=>{
KEYS.forEach((k,i)=>document.getElementById("in"+i).value=DEMO[i]);
const r=await fetch("/api/demo");render(await r.json());});
apply(lang);
</script></body></html>
"##;

pub fn clamp(x: f64) -> f64 {
    x.max(0.0).min(100.0)
}

pub fn verdict(score: f64) -> &'static str {
    if score >= 70.0 {
        "high"
    } else if score >= 40.0 {
        "mid"
    } else {
        "low"
    }
}

/// Testable core: returns (metrics, score). Inputs are sanitised so the
/// arithmetic never divides by zero.
pub fn analyze(a_in: f64, b_in: f64, c_in: f64) -> ([f64; 3], f64) {
    let a = if a_in.is_finite() { a_in } else { 0.0 };
    let b = if b_in.is_finite() && b_in > 0.0 { b_in } else { 1.0 };
    let c = if c_in.is_finite() { c_in } else { 0.0 };
    let duration = (b - a).rem_euclid(24.0);
    let cycles = duration / 1.5;
    let debt = (8.0 - duration).max(0.0);
    let score = clamp(100.0 - debt * 12.0 - (cycles - cycles.round()).abs() * 8.0 + (c - 3.0) * 4.0);
    ([duration, cycles, debt], score)
}

fn fmt(x: f64) -> String {
    format!("{:.4}", x)
}

pub fn result_json(a: f64, b: f64, c: f64) -> String {
    let (m, score) = analyze(a, b, c);
    format!(
        "{{\n  \"agente\": \"ara1659\",\n  \"input\": {{\"bedtime_hour\": {}, \"wake_hour\": {}, \"quality_1_5\": {}}},\n  \"metrics\": [{}, {}, {}],\n  \"score\": {},\n  \"verdict\": \"{}\"\n}}",
        fmt(a), fmt(b), fmt(c), fmt(m[0]), fmt(m[1]), fmt(m[2]), fmt(score), verdict(score)
    )
}

pub fn demo_json() -> String {
    result_json(DEMO[0], DEMO[1], DEMO[2])
}

pub fn health_json() -> String {
    format!("{{\"ok\":true,\"agente\":\"ara1659\",\"porta\":{}}}", PORT)
}

/// Extract a numeric field from a flat JSON object (stdlib only).
pub fn parse_field(json: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let start = json.find(&pat)? + pat.len();
    let rest = &json[start..];
    let colon = rest.find(':')?;
    let tail = rest[colon + 1..].trim_start();
    let end = tail
        .find(|ch: char| !(ch.is_ascii_digit() || matches!(ch, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(tail.len());
    tail[..end].parse::<f64>().ok()
}

pub fn parse_input(json: &str) -> Option<[f64; 3]> {
    Some([
        parse_field(json, KEYS[0])?,
        parse_field(json, KEYS[1])?,
        parse_field(json, KEYS[2])?,
    ])
}

pub fn grafico_svg() -> String {
    let (m, score) = analyze(DEMO[0], DEMO[1], DEMO[2]);
    let vals = [m[0], m[1], m[2], score];
    let labels = [METRIC_LABELS[0], METRIC_LABELS[1], METRIC_LABELS[2], "Score"];
    let max = vals.iter().fold(1.0_f64, |acc, v| acc.max(v.abs()));
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 420\" role=\"img\">\n");
    out.push_str("<rect width=\"760\" height=\"420\" rx=\"24\" fill=\"#0b1120\"/>\n");
    out.push_str(&format!(
        "<text x=\"36\" y=\"52\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"700\" fill=\"#f1f5f9\">ARA 1659 — Sleep Science Tracker</text>\n"
    ));
    for (i, v) in vals.iter().enumerate() {
        let y = 96 + i * 76;
        let w = v.abs() / max * 430.0;
        out.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#cbd5e1\">{}</text>\n",
            y + 22,
            labels[i]
        ));
        out.push_str(&format!(
            "<rect x=\"36\" y=\"{}\" width=\"{:.2}\" height=\"26\" rx=\"13\" fill=\"#f87171\"/>\n",
            y + 30,
            w
        ));
        out.push_str(&format!(
            "<text x=\"{:.2}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" font-weight=\"700\" fill=\"#f1f5f9\">{:.2}</text>\n",
            48.0 + w,
            y + 49,
            v
        ));
    }
    out.push_str("</svg>\n");
    out
}
