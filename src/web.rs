//! Trilingual page for ARA 1155 (EN default, PT, ES) — coral arc gauge hero.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1155 — Kids Companion</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#7c2d2d,transparent),radial-gradient(820px 520px at 112% 112%,#4a1530,transparent),#1c0d10;color:#fff1ec}
.wrap{max-width:1160px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffd9cf;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#ff7a66,#ffb26b);color:#3d0f08}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#f3c6b8;max-width:740px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.hero{display:flex;flex-wrap:wrap;gap:22px;align-items:center}
.arcbox{flex:1 1 300px;min-width:260px;text-align:center}
.arcbox svg{width:100%;max-width:380px;height:auto}
.stats{flex:2 1 340px;display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px}
.stat{border-radius:22px;padding:18px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12)}
.stat small{color:#ffb59d;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.stat b{font-size:clamp(26px,4vw,38px);display:block;margin-top:6px;overflow-wrap:anywhere}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;align-items:center;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px}
.row .time{font-family:monospace;font-weight:800;color:#ffb26b;min-width:52px}
.row .name{font-weight:700;flex:1 1 160px}
.chip{border-radius:999px;padding:4px 12px;font-size:13px;font-weight:700;background:rgba(255,255,255,.1)}
.chip.done{background:rgba(110,231,160,.2);color:#a7f3c9}.chip.late{background:rgba(255,122,102,.25);color:#ffc4b8}
.chip.pending{background:rgba(255,255,255,.08);color:#f3c6b8}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#200e11;color:#fff1ec;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#ff7a66,#ffb26b);color:#3d0f08;cursor:pointer;margin-top:12px}
.note{color:#e8b3a4;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1155</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><div class="hero">
<div class="arcbox">
<svg viewBox="0 0 320 200" role="img" aria-label="day completion arc">
<defs><linearGradient id="ag" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#ff7a66"/><stop offset="1" stop-color="#ffb26b"/></linearGradient></defs>
<path d="M30,170 A130,130 0 0 1 290,170" fill="none" stroke="rgba(255,255,255,.14)" stroke-width="26" stroke-linecap="round"/>
<path id="arcfg" d="M30,170 A130,130 0 0 1 290,170" fill="none" stroke="url(#ag)" stroke-width="26" stroke-linecap="round" stroke-dasharray="0 408.4"/>
<text id="arcpct" x="160" y="140" text-anchor="middle" font-size="54" font-weight="800" fill="#fff1ec">–</text>
<text id="arclabel" x="160" y="196" text-anchor="middle" font-size="16" fill="#f3c6b8"></text>
</svg>
<p class="note" id="childline"></p>
</div>
<div class="stats" id="stats"></div>
</div></section>
<section class="card"><h2 data-i18n="timeline"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Kids Companion",subtitle:"A gentle day arc for your child's routine: meals, sleep, hygiene, play, care and study — completion, punctuality and what comes next, private and offline.",arc_label:"of the day done",done_of:"tasks done",punctuality:"Punctuality (±30 min)",sleep:"Sleep done",meals:"Meals done",next_task:"Next up",pending:"Pending",timeline:"Today's routine",try:"Plan your child's day",tryhint:"Paste JSON like the example ({child, age_months, tasks:[...]}) with planned_min and done_min in minutes of the day (null = pending).",analyze:"Plan the day",limits:"Honest limits: a local routine organizer based on the times you enter. It does not replace a pediatrician or any health professional; for health, development or feeding questions, talk to your child's doctor.",age:"Age",months:"months",planned:"planned",done_at:"done",not_yet:"not yet",on_time:"on time",early:"early",late:"late",kind_meal:"Meal",kind_sleep:"Sleep",kind_hygiene:"Hygiene",kind_play:"Play",kind_care:"Care",kind_study:"Study",min:"min",none:"All done",ok:"Routine updated.",err:"Invalid JSON or routine values."},
pt:{title:"Companheiro de Crianças",subtitle:"Um arco gentil do dia para a rotina da sua criança: refeições, sono, higiene, brincadeira, cuidado e estudo — conclusão, pontualidade e o que vem a seguir, privado e offline.",arc_label:"do dia concluído",done_of:"tarefas feitas",punctuality:"Pontualidade (±30 min)",sleep:"Sono feito",meals:"Refeições feitas",next_task:"A seguir",pending:"Pendentes",timeline:"Rotina de hoje",try:"Planeje o dia da sua criança",tryhint:"Cole JSON como o exemplo ({child, age_months, tasks:[...]}) com planned_min e done_min em minutos do dia (null = pendente).",analyze:"Planejar o dia",limits:"Limites honestos: organizador local de rotina a partir dos horários que você informa. Não substitui pediatra nem qualquer profissional de saúde; para dúvidas de saúde, desenvolvimento ou alimentação, fale com o médico da criança.",age:"Idade",months:"meses",planned:"planejado",done_at:"feito",not_yet:"ainda não",on_time:"no horário",early:"adiantado",late:"atrasado",kind_meal:"Refeição",kind_sleep:"Sono",kind_hygiene:"Higiene",kind_play:"Brincadeira",kind_care:"Cuidado",kind_study:"Estudo",min:"min",none:"Tudo feito",ok:"Rotina atualizada.",err:"JSON ou valores da rotina inválidos."},
es:{title:"Compañero de Niños",subtitle:"Un arco amable del día para la rutina de tu niño o niña: comidas, sueño, higiene, juego, cuidado y estudio — finalización, puntualidad y lo que sigue, privado y sin conexión.",arc_label:"del día completado",done_of:"tareas hechas",punctuality:"Puntualidad (±30 min)",sleep:"Sueño hecho",meals:"Comidas hechas",next_task:"A continuación",pending:"Pendientes",timeline:"Rutina de hoy",try:"Planifica el día de tu niño o niña",tryhint:"Pega JSON como el ejemplo ({child, age_months, tasks:[...]}) con planned_min y done_min en minutos del día (null = pendiente).",analyze:"Planificar el día",limits:"Límites honestos: organizador local de rutina a partir de los horarios que introduces. No sustituye a un pediatra ni a ningún profesional de la salud; ante dudas de salud, desarrollo o alimentación, habla con el médico del niño.",age:"Edad",months:"meses",planned:"planificado",done_at:"hecho",not_yet:"todavía no",on_time:"a tiempo",early:"adelantado",late:"tarde",kind_meal:"Comida",kind_sleep:"Sueño",kind_hygiene:"Higiene",kind_play:"Juego",kind_care:"Cuidado",kind_study:"Estudio",min:"min",none:"Todo hecho",ok:"Rutina actualizada.",err:"JSON o valores de la rutina no válidos."}};
let lang=localStorage.getItem("ara1155-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function hhmm(m){return String(Math.floor(m/60)).padStart(2,"0")+":"+String(m%60).padStart(2,"0");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],d=data;
 const arcLen=408.4;
 document.getElementById("arcfg").setAttribute("stroke-dasharray",(d.completion_pct/100*arcLen).toFixed(1)+" "+arcLen);
 document.getElementById("arcpct").textContent=d.completion_pct+"%";
 document.getElementById("arclabel").textContent=t.arc_label;
 document.getElementById("childline").textContent=d.child+" · "+t.age+": "+d.age_months+" "+t.months+" · "+d.done+"/"+d.total+" "+t.done_of;
 const cards=[[t.punctuality,d.punctuality_pct+"%"],[t.sleep,d.sleep_minutes+" "+t.min],[t.meals,d.meal_minutes+" "+t.min],[t.pending,String(d.pending_count)],[t.next_task,d.next_task?d.next_task+" · "+hhmm(d.next_planned_min):t.none]];
 document.getElementById("stats").innerHTML=cards.map(c=>'<div class="stat"><small>'+c[0]+'</small><b>'+c[1]+'</b></div>').join("");
 document.getElementById("rows").innerHTML=d.tasks.map(x=>{
  const st=x.status==="done"?'<span class="chip '+(x.punctuality==="late"?"late":"done")+'">'+t.done_at+" "+hhmm(x.done_min)+" · "+t[x.punctuality]+" ("+(x.delta_min>0?"+":"")+x.delta_min+" "+t.min+")</span>"
   :'<span class="chip pending">'+t.not_yet+"</span>";
  return '<div class="row"><span class="time">'+hhmm(x.planned_min)+'</span><span class="name">'+x.name+'</span><span class="chip">'+t["kind_"+x.kind]+'</span><span>'+x.duration_min+" "+t.min+"</span>"+st+"</div>";}).join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1155-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({child:"Luna",age_months:48,tasks:[{name:"Breakfast",kind:"meal",planned_min:450,done_min:455,duration_min:25},{name:"Nap",kind:"sleep",planned_min:780,done_min:null,duration_min:90}]},null,2);
apply();
</script></body></html>
"##;
