
pub fn pagina() -> String {
    r#"<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 217 — Grupos de Estudo</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#eef2ff;
background:radial-gradient(900px 500px at 15% -10%,#3730a3,transparent),radial-gradient(800px 480px at 95% 0,#155e75,transparent),#12102e;min-height:100vh}
header{display:flex;gap:16px;align-items:center;padding:22px 32px;flex-wrap:wrap}
.logo{width:52px;height:52px;border-radius:16px;background:linear-gradient(135deg,#6366f1,#a3e635);display:grid;place-items:center;font-weight:900;color:#12102e}
h1{margin:0;font-size:26px}.sub{color:#a5b4fc;margin-top:2px}
nav{margin-left:auto;display:flex;gap:8px}.pill{padding:8px 16px;border-radius:999px;background:rgba(255,255,255,.08);color:#c7d2fe;border:1px solid rgba(255,255,255,.14)}
.pill.on{background:#a3e635;color:#12102e;font-weight:700}
main{display:grid;grid-template-columns:420px 1fr;gap:20px;padding:6px 32px 32px}
@media(max-width:900px){main{grid-template-columns:1fr}}
.card{background:rgba(38,34,92,.55);backdrop-filter:blur(14px);border:1px solid rgba(165,180,252,.25);border-radius:28px;padding:26px}
.hero{text-align:center}.hero h2{color:#a5b4fc;letter-spacing:.14em;font-size:13px;text-transform:uppercase}
.ring{width:260px;height:260px;margin:14px auto;border-radius:50%;display:grid;place-items:center;
background:conic-gradient(#a3e635 var(--p,75%),rgba(255,255,255,.1) 0)}
.ring>div{width:212px;height:212px;border-radius:50%;background:#17143d;display:grid;place-items:center;align-content:center}
#relogio{font-size:58px;font-weight:900;font-variant-numeric:tabular-nums}.fase{color:#a5b4fc}
button{background:#6366f1;color:white;border:0;border-radius:999px;padding:12px 26px;font-size:16px;font-weight:700;cursor:pointer}
button.alt{background:rgba(255,255,255,.1)}
.aneis{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:16px}
.membro{text-align:center}.anel{width:118px;height:118px;margin:6px auto;border-radius:50%;display:grid;place-items:center;
background:conic-gradient(var(--c) var(--p),rgba(255,255,255,.1) 0)}
.anel>div{width:92px;height:92px;border-radius:50%;background:#1b1850;display:grid;place-items:center;font-size:24px;font-weight:900}
.nome{font-weight:800;font-size:18px}.det{color:#a5b4fc;font-size:13px;line-height:1.5}
.big{font-size:44px;font-weight:900}.row{display:flex;gap:16px;flex-wrap:wrap}.row .card{flex:1;min-width:180px}
</style></head><body>
<header><div class="logo">217</div><div><h1>Grupos de Estudo</h1><div class="sub" id="grupo">estudar junto, com ritmo e apoio mútuo</div></div>
<nav><span class="pill on">Sessão</span><span class="pill">Metas</span><span class="pill">Apoio</span></nav></header>
<main>
<section class="card hero"><h2>Pomodoro coletivo</h2>
<div class="ring" id="ring"><div><div id="relogio">25:00</div><div class="fase" id="fase">foco · ciclo 1 de 4</div></div></div>
<button id="btn">Começar juntos</button> <button class="alt" id="reset">Reiniciar</button>
<p class="det" id="sessao"></p></section>
<section>
<div class="row"><div class="card"><div class="big" id="total">—</div><div class="det">minutos estudados pelo grupo</div></div>
<div class="card"><div class="big" id="prog">—</div><div class="det">da meta coletiva</div></div>
<div class="card"><div class="big" id="apoio">—</div><div class="det">precisa de apoio na próxima sessão</div></div></div>
<div class="card" style="margin-top:16px"><h2 style="margin-top:0">Metas em anéis</h2><div class="aneis" id="aneis"></div></div>
</section></main>
<script>
let foco=25,pausa=5,ciclos=4,restante=25*60,ciclo=1,emPausa=false,timer=null;
const cores=['#818cf8','#a3e635','#38bdf8','#f472b6'];
function fmt(s){return String(Math.floor(s/60)).padStart(2,'0')+':'+String(s%60).padStart(2,'0')}
function desenha(){document.getElementById('relogio').textContent=fmt(restante);
 const total=(emPausa?pausa:foco)*60;document.getElementById('ring').style.setProperty('--p',(100*restante/total)+'%');
 document.getElementById('fase').textContent=(emPausa?'pausa':'foco')+' · ciclo '+ciclo+' de '+ciclos;}
document.getElementById('btn').onclick=e=>{if(timer){clearInterval(timer);timer=null;e.target.textContent='Retomar';return}
 e.target.textContent='Pausar';timer=setInterval(()=>{restante--;if(restante<0){
  if(!emPausa&&ciclo<ciclos){emPausa=true;restante=pausa*60}else if(emPausa){emPausa=false;ciclo++;restante=foco*60}
  else{clearInterval(timer);timer=null;restante=0;document.getElementById('fase').textContent='sessão concluída — parabéns, turma!'}}desenha()},1000)};
document.getElementById('reset').onclick=()=>{clearInterval(timer);timer=null;ciclo=1;emPausa=false;restante=foco*60;
 document.getElementById('btn').textContent='Começar juntos';desenha()};
fetch('/api/demo').then(r=>r.json()).then(d=>{foco=d.pomodoro.foco;pausa=d.pomodoro.pausa;ciclos=d.pomodoro.ciclos;restante=foco*60;desenha();
 document.getElementById('grupo').textContent=d.grupo+' · estudar junto, com ritmo e apoio mútuo';
 document.getElementById('total').textContent=d.total_minutos+' min';
 document.getElementById('prog').textContent=d.progresso_grupo+'%';
 document.getElementById('apoio').textContent=d.precisa_apoio.join(', ')||'ninguém';
 document.getElementById('sessao').textContent=ciclos+' ciclos de '+foco+' min + pausas de '+pausa+' min = '+d.pomodoro.duracao_sessao+' min de sessão';
 document.getElementById('aneis').innerHTML=d.membros.map((m,i)=>
  `<div class="membro"><div class="anel" style="--p:${m.percentual}%;--c:${cores[i%4]}"><div>${m.percentual}%</div></div>
   <div class="nome">${m.nome}</div><div class="det">${m.minutos} de ${m.meta} min<br>${m.sessoes} sessões · ${m.ritmo} min/sessão<br>${m.apoios} apoios dados</div></div>`).join('')});
desenha();
</script></body></html>"#.to_string()
}
