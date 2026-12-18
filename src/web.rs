
use crate::core;
use crate::json::parse;
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 15590;
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1559 — Small Business Legal Checklist</title>
<style>
*{box-sizing:border-box}:root{--acc:#fbbf24;--acc2:#f59e0b;--mut:#a8b6c4}
body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 500px at 12% -10%,color-mix(in srgb,var(--acc) 32%,transparent),transparent),radial-gradient(800px 520px at 112% 112%,color-mix(in srgb,var(--acc2) 26%,transparent),transparent),#0a0e14;color:#f2f6fa}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,var(--acc),var(--acc2));color:#10131a}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:var(--mut);max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:minmax(280px,440px) 1fr;gap:18px;margin-top:22px}
@media(max-width:860px){.grid{grid-template-columns:1fr}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0}
.scorebar{height:14px;border-radius:999px;background:rgba(255,255,255,.12);overflow:hidden;margin:14px 0 6px}
.scorebar i{display:block;height:100%;width:0;background:linear-gradient(90deg,var(--acc),var(--acc2));border-radius:999px;transition:width .6s}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:var(--mut);font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;align-items:center;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid var(--acc)}
.row.warn{border-color:#facc15}.row.bad{border-color:#ef4444}.row small{color:var(--mut)}
.bar{flex:1 1 120px;height:8px;border-radius:999px;background:rgba(255,255,255,.12);overflow:hidden}.bar i{display:block;height:100%;background:var(--acc)}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#070b11;color:#eef6fb;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,var(--acc),var(--acc2));color:#10131a;cursor:pointer;margin-top:12px}
.note{color:var(--mut);font-size:14px;line-height:1.55;margin-top:18px}.warnbox{color:#fde68a}
.shop{border-radius:22px;overflow:hidden;border:1px solid rgba(255,255,255,.16)}.awning{height:64px;background:repeating-linear-gradient(90deg,var(--acc) 0 44px,#fff7e0 44px 88px);clip-path:polygon(0 0,100% 0,100% 72%,95% 100%,90% 72%,85% 100%,80% 72%,75% 100%,70% 72%,65% 100%,60% 72%,55% 100%,50% 72%,45% 100%,40% 72%,35% 100%,30% 72%,25% 100%,20% 72%,15% 100%,10% 72%,5% 100%,0 72%)}.counter{background:linear-gradient(180deg,rgba(255,255,255,.09),rgba(0,0,0,.25));padding:26px}.counter b{font-size:56px;display:block}.counter span{color:var(--mut);text-transform:uppercase;letter-spacing:.1em;font-size:13px}.shelf{height:14px;margin-top:22px;border-radius:6px;background:linear-gradient(90deg,#8a5a2b,#c98a3d,#8a5a2b);box-shadow:0 34px 0 -6px rgba(255,255,255,.14),0 68px 0 -6px rgba(255,255,255,.09)}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1559</strong><span style="padding:8px 4px" data-i18n="local"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><div class="shop"><div class="awning"></div><div class="counter"><b id="headline">–</b><span data-i18n="hero"></span><div class="shelf"></div></div></div>
<div class="scorebar"><i id="scorefill"></i></div>
<p><span data-i18n="score"></span>: <strong id="score">–</strong>/100</p></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis">
<div class="kpi"><span data-i18n="k1"></span><b id="k1">–</b></div>
<div class="kpi"><span data-i18n="k2"></span><b id="k2">–</b></div>
<div class="kpi"><span data-i18n="k3"></span><b id="k3">–</b></div>
<div class="kpi"><span data-i18n="k4"></span><b id="k4">–</b></div></div>
<h2 data-i18n="list"></h2><div id="rows"></div><div id="warnings" class="note warnbox"></div></section>
</div>
<section class="card" style="margin-top:18px"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={"en": {"title": "Small Business Legal Checklist", "subtitle": "Licenses, taxes and contracts on the shop counter — nothing overdue hiding.", "hero": "Shop counter", "indicators": "Indicators", "k1": "Done", "k2": "Overdue", "k3": "Critical pending", "k4": "Next due (days)", "list": "Obligations by due date", "try": "Try your own data", "tryhint": "Paste JSON like the example and analyze locally — nothing leaves this machine.", "analyze": "Analyze", "score": "Score", "limits": "Planning aid only — this is not legal advice and does not replace a qualified lawyer, accountant or official body. Rules, deadlines and forms vary by place and change over time; confirm with official sources before acting.", "ok": "Analysis updated.", "err": "Invalid JSON or data — check the example shape.", "local": "Local & private · 127.0.0.1 only · no telemetry"}, "pt": {"title": "Checklist Jurídico da Pequena Empresa", "subtitle": "Licenças, impostos e contratos no balcão da loja — nada vencido escondido.", "hero": "Balcão da loja", "indicators": "Indicadores", "k1": "Feitas", "k2": "Vencidas", "k3": "Críticas pendentes", "k4": "Próximo venc. (dias)", "list": "Obrigações por vencimento", "try": "Teste com seus dados", "tryhint": "Cole JSON como o exemplo e analise localmente — nada sai desta máquina.", "analyze": "Analisar", "score": "Nota", "limits": "Apenas ajuda de planejamento — isto não é aconselhamento jurídico e não substitui advogado, contador ou órgão oficial qualificado. Regras, prazos e formulários variam por local e mudam com o tempo; confirme em fontes oficiais antes de agir.", "ok": "Análise atualizada.", "err": "JSON ou dados inválidos — confira o formato do exemplo.", "local": "Local e privado · só 127.0.0.1 · sem telemetria"}, "es": {"title": "Lista Legal de la Pequeña Empresa", "subtitle": "Licencias, impuestos y contratos en el mostrador: nada vencido escondido.", "hero": "Mostrador de la tienda", "indicators": "Indicadores", "k1": "Hechas", "k2": "Vencidas", "k3": "Críticas pendientes", "k4": "Próximo venc. (días)", "list": "Obligaciones por vencimiento", "try": "Prueba con tus datos", "tryhint": "Pega JSON como el ejemplo y analiza localmente: nada sale de esta máquina.", "analyze": "Analizar", "score": "Nota", "limits": "Solo ayuda de planificación: esto no es asesoramiento legal y no sustituye a un abogado, contador u organismo oficial cualificado. Las reglas, plazos y formularios varían según el lugar y cambian con el tiempo; confirma en fuentes oficiales antes de actuar.", "ok": "Análisis actualizado.", "err": "JSON o datos no válidos: revisa el formato del ejemplo.", "local": "Local y privado · solo 127.0.0.1 · sin telemetría"}};
let lang=localStorage.getItem("ara1559-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data;
 document.getElementById("headline").textContent=d.headline;
 document.getElementById("score").textContent=d.score;
 document.getElementById("scorefill").style.width=Math.max(0,Math.min(100,d.score))+"%";
 ["k1","k2","k3","k4"].forEach((id,i)=>document.getElementById(id).textContent=d.kpi_values[i]);
 document.getElementById("rows").innerHTML=d.rows.map(r=>'<div class="row '+esc(r.status)+'"><strong>'+esc(r.title)+'</strong><small>'+esc(r.detail)+'</small><span class="bar"><i style="width:'+Math.max(0,Math.min(100,r.bar))+'%"></i></span></div>').join("");
 document.getElementById("warnings").innerHTML=d.warnings.map(w=>"⚠ "+esc(w)).join("<br>");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1559-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/checklist",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"items": [{"name": "Business license renewal", "category": "licenses", "due_in_days": 18, "done": false, "critical": true}, {"name": "Monthly tax filing", "category": "tax", "due_in_days": 5, "done": false, "critical": true}, {"name": "Employee contracts archived", "category": "labor", "due_in_days": -20, "done": true, "critical": false}, {"name": "Fire safety certificate", "category": "licenses", "due_in_days": -6, "done": false, "critical": true}, {"name": "Supplier contract review", "category": "contracts", "due_in_days": 25, "done": false, "critical": false}, {"name": "Privacy notice published", "category": "privacy", "due_in_days": -45, "done": true, "critical": false}, {"name": "Insurance policy renewal", "category": "contracts", "due_in_days": 40, "done": false, "critical": false}, {"name": "Payroll charges paid", "category": "labor", "due_in_days": 9, "done": true, "critical": true}]},null,2);
apply();
</script></body></html>"##;
pub fn health_json() -> String { format!("{{\"ok\":true,\"agente\":\"ara1559\",\"porta\":{}}}", PORT) }
fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let msg = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
    let _ = stream.write_all(msg.as_bytes());
}
fn handle(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new(); let mut chunk = [0u8; 4096];
    let mut header_end = None; let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) { Ok(0) => break, Ok(m) => buf.extend_from_slice(&chunk[..m]), Err(_) => return }
        if header_end.is_none() {
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                for line in head.lines() {
                    if let Some(v) = line.strip_prefix("content-length:") {
                        content_length = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(he) = header_end { if buf.len() >= he + content_length { break; } }
        if buf.len() > 1_000_000 { break; }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
    let mut it = head.split_whitespace();
    let method = it.next().unwrap_or(""); let path = it.next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, "200 OK", "text/html", PAGE),
        ("GET", "/api/health") => respond(&mut stream, "200 OK", "application/json", &health_json()),
        ("GET", "/api/demo") => respond(&mut stream, "200 OK", "application/json", &core::demo().to_json()),
        ("POST", "/api/checklist") => {
            match parse(body).and_then(|v| core::analyze(&v)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &s.to_json()),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
            }
        }
        _ => respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}"),
    }
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ara1559 on http://127.0.0.1:{PORT}");
    for stream in listener.incoming() {
        if let Ok(s) = stream { std::thread::spawn(move || handle(s)); }
    }
    Ok(())
}
