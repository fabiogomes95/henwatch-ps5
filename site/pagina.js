// A página do HENwatch: desenha a tela que o Rust monta e busca no GitHub o que ele pede.
// Todo texto entra por `textContent`: o que vem do GitHub nunca é interpretado como HTML.
const KEY = "henwatch";
const API = "https://api.github.com";
/** Recarregar a página antes disso, em segundos, usa as respostas que o navegador já tem. */
const RECENT = 10 * 60;

const $ = (id) => document.getElementById(id);
const now = () => Math.floor(Date.now() / 1000);

let core;
let screen = { projects: [], news: 0, headline: "" };
let firmwares = [];
let nextCheck = 0;
let busy = "";
let open = 0;
let settings = false;

// --- Rust ---

/** Um pedido ao Rust. A memória pode crescer durante a chamada: ela é lida de novo depois. */
function ask(request) {
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const at = core.reserve(bytes.length);
  new Uint8Array(core.memory.buffer, at, bytes.length).set(bytes);
  const packed = BigInt.asUintN(64, core.ask(at, bytes.length));
  const [start, length] = [Number(packed >> 32n), Number(packed & 0xffffffffn)];
  const told = JSON.parse(new TextDecoder().decode(new Uint8Array(core.memory.buffer, start, length)));
  core.release(start, length);
  if (told.screen) {
    screen = told.screen;
    nextCheck = told.nextCheck;
    if (told.save && request.do !== "open") save(told.save);
  }
  return told;
}

function save(text) {
  try {
    localStorage.setItem(KEY, text);
  } catch {
    screen.problem = "O navegador não deixou guardar os dados. O que você marcar se perde ao fechar a página.";
  }
}

function saved() {
  try {
    return localStorage.getItem(KEY);
  } catch {
    return null;
  }
}

/** Repete o pedido até não faltar nenhuma resposta. */
async function complete(request, cache = "no-cache") {
  const replies = {};
  for (;;) {
    const { want } = ask({ ...request, replies });
    if (want.length === 0) return;
    await Promise.all(want.map(async (path) => (replies[path] = await get(path, cache))));
  }
}

async function get(path, cache) {
  try {
    const reply = await fetch(API + path, { cache, headers: { Accept: "application/vnd.github+json" }, signal: AbortSignal.timeout(30000) });
    const number = (name) => (reply.headers.has(name) ? Number(reply.headers.get(name)) || 0 : null);
    return {
      status: reply.status,
      body: await reply.text(),
      remaining: number("x-ratelimit-remaining"),
      reset: number("x-ratelimit-reset"),
      retryAfter: number("retry-after"),
    };
  } catch {
    return { status: 0, body: "" };
  }
}

async function check(at = now(), cache) {
  if (busy) return;
  busy = "check";
  ask({ do: "show", checking: true });
  draw();
  await complete({ do: "check", now: at }, cache);
  busy = "";
  draw();
}

// --- Desenho ---

const DRAWINGS = {
  upToDate: "M3 8.5 6.5 12 13.5 4.5",
  worth: "M8 2 14.5 13.5H1.5ZM8 6.5V9.3M8 11.4V11.5",
  failed: "M4 4 12 12M12 4 4 12",
  checking: "M13.5 8A5.5 5.5 0 1 0 8 13.5",
  news: "M8 6.5A1.5 1.5 0 1 0 8 9.5 1.5 1.5 0 1 0 8 6.5",
  plus: "M8 3V13M3 8H13",
  more: "M3 8h.01M8 8h.01M13 8h.01",
  gear: gear(),
};
const INKS = { upToDate: "var(--ok)", worth: "var(--warning)", failed: "var(--danger)" };

function gear() {
  let path = "";
  for (let i = 0; i < 32; i++) {
    const radius = i % 4 < 2 ? 7.2 : 5.4;
    const angle = ((i - 0.5 + (i % 2 ? -0.15 : 0.15)) * Math.PI) / 16;
    path += `${i ? "L" : "M"}${(8 + radius * Math.cos(angle)).toFixed(2)} ${(8 + radius * Math.sin(angle)).toFixed(2)}`;
  }
  return path + "ZM10.3 8A2.3 2.3 0 1 0 5.7 8 2.3 2.3 0 1 0 10.3 8";
}

function icon(kind) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", DRAWINGS[kind]);
  if (kind === "more" || kind === "news") svg.style.strokeWidth = kind === "more" ? 2.6 : 3;
  if (INKS[kind]) svg.style.color = INKS[kind];
  svg.append(path);
  return svg;
}

/** `el("p.muted", { hidden: true }, "texto", outro)` */
function el(name, props = {}, ...children) {
  const [tag, ...classes] = name.split(".");
  const node = document.createElement(tag);
  node.classList.add(...classes);
  for (const [key, value] of Object.entries(props)) {
    if (key.includes("-") || key === "role") node.setAttribute(key, value);
    else node[key] = value;
  }
  node.append(...children.filter((child) => child !== null && child !== ""));
  return node;
}

function link(name, address, ...children) {
  // O Rust já monta o endereço; esta é a última conferência antes de virar link.
  const href = address.startsWith("https://github.com/") ? address : "https://github.com/";
  return el(name, { href, target: "_blank", rel: "noopener noreferrer" }, ...children);
}

const long = new Intl.DateTimeFormat("pt-BR", { day: "numeric", month: "long" });
const short = new Intl.DateTimeFormat("pt-BR", { day: "numeric", month: "short" });
const hour = new Intl.DateTimeFormat("pt-BR", { hour: "2-digit", minute: "2-digit" });
const day = (iso) => (iso ? long.format(new Date(iso)) : "");
const brief = (iso) => (iso ? short.format(new Date(iso)).replace(" de ", " ").replace(".", "") : "");

function draw() {
  open = Math.max(0, Math.min(open, screen.projects.length - 1));
  $("headline").textContent = settings ? "· Configurações" : screen.headline && `· ${screen.headline}`;
  $("seen").hidden = settings || screen.news === 0;
  $("seen").disabled = busy !== "";
  $("check").disabled = busy !== "" || screen.projects.length === 0;
  $("gear").setAttribute("aria-pressed", settings);
  drawChecked();
  drawList();
  if (settings) drawSettings();
  else drawPanel();
}

function drawChecked() {
  const at = screen.checkedAt && new Date(screen.checkedAt * 1000);
  const today = at && at.toDateString() === new Date().toDateString();
  const when = at && (today ? `às ${hour.format(at)}` : `em ${long.format(at)}, às ${hour.format(at)}`);
  $("checked").textContent = screen.problem ?? (busy === "check" ? "Verificando" : when ? `Verificado ${when}` : "Ainda não verificado");
}

/** Troca o conteúdo sem perder o foco de quem está no teclado. */
function replace(node, ...children) {
  const key = node.contains(document.activeElement) && document.activeElement.dataset.key;
  node.replaceChildren(...children);
  if (key) node.querySelector(`[data-key="${CSS.escape(key)}"]`)?.focus({ preventScroll: true });
}

function drawList() {
  const tone = { worth: "warning", failed: "danger", news: "" };
  replace(
    $("list"),
    ...screen.projects.map((project, index) => {
      const state = el("span", {}, project.stateText);
      state.className = `small ${tone[project.state] ?? "muted"}`;
      const mark = el(project.state === "checking" ? "b.checking" : "b", {}, icon(project.state));
      const button = el("button.project", { type: "button", "aria-current": !settings && index === open }, el("span", {}, el("span.name", {}, project.name), state), mark);
      button.dataset.key = project.repo;
      button.onclick = () => {
        open = index;
        settings = false;
        draw();
        // No celular, o painel fica embaixo da lista.
        if (matchMedia("(max-width: 719px)").matches) $("panel").scrollIntoView();
      };
      return el("li", {}, button);
    }),
  );
}

function drawPanel() {
  const project = screen.projects[open];
  if (!project) {
    const add = el("button", { type: "button", onclick: startAdding }, "Adicionar projeto");
    replace($("panel"), el("p", {}, "Nenhum projeto acompanhado."), add);
    return;
  }
  const question = el("div.question", { hidden: true });
  const parts = [
    el(
      "div",
      {},
      el("div.title", {}, el("h2", {}, project.name), menu(project, question)),
      el(
        "p.facts.muted.small",
        {},
        project.range && el("span.mono", {}, project.range),
        project.date && el("span", {}, day(project.date)),
        el("span.mono", {}, `· ${project.mode}`),
      ),
    ),
    question,
    project.latest && el("div", {}, el("p.muted.small", {}, project.mode === "releases" ? "Última versão" : "Último commit"), el("p.strong.latest", {}, project.latest)),
    project.notice && el(project.state === "failed" ? "div.notice.danger" : "div.notice", { role: "status" }, icon(project.state === "failed" ? "failed" : "news"), el("p", {}, project.notice)),
    project.tide.length > 0 && graph(project),
    project.quiet && el("p", {}, project.quiet),
    project.hidden && el("p.muted", {}, project.hidden),
    ...history(project),
    project.binaries && el("p", {}, `Executáveis alterados: ${project.binaries}`),
    el("p", {}, link("a.go", project.link, project.linkText)),
  ];
  replace($("panel"), ...parts.filter(Boolean));
}

function menu(project, question) {
  const items = el("div", { hidden: true });
  const button = el("button.icon", { type: "button", "aria-label": `Opções de ${project.name}`, "aria-expanded": false }, icon("more"));
  const show = (on) => {
    items.hidden = !on;
    button.setAttribute("aria-expanded", on);
  };
  const remove = el("button", { type: "button" }, "Remover projeto");
  const keep = el("button", { type: "button" }, "Cancelar");
  const sure = el("button.danger", { type: "button" }, "Remover projeto");
  button.onclick = () => {
    show(items.hidden);
    if (!items.hidden) remove.focus();
  };
  remove.onclick = () => {
    show(false);
    question.hidden = false;
    keep.focus();
  };
  keep.onclick = () => {
    question.hidden = true;
    button.focus();
  };
  sure.onclick = () => {
    ask({ do: "remove", repo: project.repo });
    draw();
    $("panel").focus();
  };
  question.onkeydown = (event) => event.key === "Escape" && keep.click();
  items.append(remove);
  const box = el("div.menu", {}, button, items);
  box.onkeydown = (event) => {
    if (event.key !== "Escape" || items.hidden) return;
    event.stopPropagation();
    show(false);
    button.focus();
  };
  box.onfocusout = (event) => !box.contains(event.relatedTarget) && show(false);
  question.append(
    el("p.strong", {}, `Remover ${project.name} da lista?`),
    el("p.muted", {}, `O site deixa de acompanhar. Para trazer de volta, adicione ${project.repo}.`),
    el("div.buttons", {}, keep, sure),
  );
  return box;
}

/** Um traço por mudança: para cima, firmware e correções; depois do tracejado, o que é novo. */
function graph(project) {
  const { tide: ticks, fresh } = project;
  const past = ticks.length - Math.min(fresh, ticks.length);
  const count = `${ticks.length} ${ticks.length === 1 ? "mudança" : "mudanças"} desde ${day(ticks[0].date)}; ${fresh} ${fresh === 1 ? "nova" : "novas"}`;
  const line = el("div.tide", { tabIndex: 0, role: "img", "aria-label": count });
  line.dataset.key = "tide";
  const tip = el("div.tip", { hidden: true, role: "status" });
  const marks = ticks.map((tick) => {
    const mark = el("i");
    for (const name of ["above", "docs", "fresh"]) mark.classList.toggle(name, tick[name]);
    return mark;
  });
  marks.forEach((mark, index) => {
    if (index === past && past > 0) line.append(el("i.split"));
    line.append(mark);
  });
  let pointed = -1;
  const point = (index) => {
    marks[pointed]?.classList.remove("pointed");
    pointed = index;
    tip.hidden = index < 0;
    if (index < 0) return;
    marks[index].classList.add("pointed");
    const tick = ticks[index];
    const around = sameDay(ticks, index);
    tip.replaceChildren(el("p", {}, tick.title), el("p.muted.small", {}, `${tick.kind} · ${day(tick.date)}`), ...(around ? [el("p.muted.small", {}, around)] : []));
    const room = line.parentElement.clientWidth - tip.offsetWidth;
    tip.style.left = `${Math.max(0, Math.min(room, marks[index].offsetLeft - tip.offsetWidth / 2))}px`;
  };
  line.onpointermove = (event) => point(marks.indexOf(event.target));
  line.onpointerdown = line.onpointermove;
  line.onpointerleave = (event) => event.pointerType === "mouse" && point(-1);
  line.onfocus = () => line.matches(":focus-visible") && point(ticks.length - 1);
  line.onblur = () => point(-1);
  line.onkeydown = (event) => {
    const step = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!step) return;
    event.preventDefault();
    point(Math.max(0, Math.min(ticks.length - 1, pointed + step)));
  };
  const news = fresh > 0 && el("span.strong", {}, fresh === 1 ? "1 novo" : `${fresh} novos`);
  return el(
    "div.graph",
    {},
    line,
    tip,
    el("p.legend.small", {}, el("span.muted", {}, `Desde ${day(ticks[0].date)}`), news || null),
    el("p.muted.small", {}, "Traço para cima: firmware ou correção. Para baixo: outras mudanças."),
  );
}

/** "Nesse dia: 5 mudanças, 2 de firmware ou correção". Vazio se foi a única do dia. */
function sameDay(ticks, index) {
  const that = day(ticks[index].date);
  // O primeiro dia pode ter mudanças que não couberam no gráfico.
  if (ticks.length >= 40 && that === day(ticks[0].date)) return "";
  const same = ticks.filter((tick) => day(tick.date) === that);
  const worth = same.filter((tick) => tick.above).length;
  return same.length < 2 ? "" : `Nesse dia: ${same.length} mudanças${worth > 0 ? `, ${worth} de firmware ou correção` : ""}`;
}

function history(project) {
  const part = (name, title, items) =>
    items.length > 0 &&
    el(
      name,
      {},
      el(items[0].fresh ? "h3" : "h3.muted", {}, title),
      el(
        "ul.history",
        {},
        ...items.map((item) => {
          const row = link(
            item.fresh ? "a.new" : "a",
            item.link,
            el("span.label.mono", {}, item.label),
            el("span.what", {}, item.title + (item.prerelease ? " (pré-lançamento)" : "")),
            el(item.fresh && item.above ? "span.kind.small.strong" : "span.kind.small.muted", {}, item.kind),
            el("span.day.mono.muted", {}, brief(item.date)),
          );
          row.dataset.key = item.link + item.label;
          return el("li", {}, row, item.notes && el("p.notes", {}, item.notes));
        }),
      ),
    );
  const fresh = project.history.filter((item) => item.fresh);
  const past = project.history.filter((item) => !item.fresh);
  return [part("div", "Novo desde a última visita", fresh), part(fresh.length > 0 ? "div.seen" : "div", "Histórico recente", past)];
}

function drawSettings() {
  const select = el("select", { id: "firmware" }, el("option", { value: "" }, "Não informado"), ...firmwares.map((version) => el("option", { value: version }, version)));
  select.value = screen.firmware;
  select.dataset.key = "firmware";
  select.onchange = () => {
    ask({ do: "firmware", version: select.value });
    draw();
  };
  const filter = el("input", { type: "checkbox", checked: screen.onlyMine, disabled: screen.firmware === "", "aria-describedby": "about" });
  filter.dataset.key = "filter";
  filter.onchange = () => {
    ask({ do: "onlyMine", on: filter.checked });
    draw();
  };
  const about = screen.firmware === "" ? "Informe o firmware para usar." : "Esconde as novidades de firmware que não cobrem a sua versão. As correções e o resto continuam aparecendo.";
  replace(
    $("panel"),
    el("h2", {}, "Configurações"),
    el(
      "div.settings",
      {},
      el("label", { htmlFor: "firmware" }, "Firmware do seu PlayStation 5"),
      select,
      el("p.muted.small", {}, "Só para destacar o que te afeta."),
      el("label.toggle", {}, filter, "Mostrar só o que afeta meu console"),
      el("p.muted.small", { id: "about" }, about),
    ),
    el("p.muted.small.settings", {}, "Tudo fica guardado só neste navegador. As consultas vão direto para o GitHub."),
  );
}

// --- Adicionar ---

function startAdding() {
  $("opener").hidden = true;
  $("form").hidden = false;
  $("address").focus();
}

function stopAdding() {
  $("form").reset();
  $("wrong").textContent = "";
  $("form").hidden = true;
  $("opener").hidden = false;
}

async function add(event) {
  event.preventDefault();
  const address = $("address").value.trim();
  if (!address || busy) return;
  busy = "add";
  $("submit").textContent = "Procurando";
  $("submit").disabled = $("cancel").disabled = $("address").readOnly = true;
  $("wrong").textContent = "";
  draw();
  await complete({ do: "add", address, now: now() });
  busy = "";
  $("submit").textContent = "Adicionar";
  $("submit").disabled = $("cancel").disabled = $("address").readOnly = false;
  if (screen.addError) {
    $("wrong").textContent = screen.addError;
  } else {
    stopAdding();
    settings = false;
    open = screen.projects.length - 1;
  }
  draw();
}

// --- Início ---

/** Abre o que está guardado. Se a última verificação é recente, não gasta consultas. */
function restore() {
  firmwares = ask({ do: "open", saved: saved() }).firmwares;
  draw();
  const age = now() - (screen.checkedAt ?? 0);
  return age >= 0 && age < RECENT ? check(screen.checkedAt, "force-cache") : check();
}

async function start() {
  $("gear").append(icon("gear"));
  $("opener").prepend(icon("plus"));
  try {
    const { instance } = await WebAssembly.instantiateStreaming(fetch("henwatch.wasm"));
    core = instance.exports;
  } catch {
    $("panel").replaceChildren(el("p.danger", {}, "A página não carregou por completo. Recarregue ou use um navegador mais novo."));
    return;
  }
  $("check").onclick = () => check();
  $("seen").onclick = () => {
    ask({ do: "seen" });
    draw();
    $("check").focus();
  };
  $("gear").onclick = () => {
    settings = !settings;
    draw();
  };
  $("opener").onclick = startAdding;
  $("cancel").onclick = () => {
    stopAdding();
    $("opener").focus();
  };
  $("form").onsubmit = add;
  $("form").onkeydown = (event) => event.key === "Escape" && !busy && $("cancel").click();
  document.onkeydown = (event) => {
    if (event.key === "Escape" && settings) $("gear").click();
  };
  // Outra aba mudou o que está guardado: recomeça de lá, para uma não desfazer a outra.
  addEventListener("storage", (event) => event.key === KEY && !busy && restore());
  setInterval(() => now() >= nextCheck && document.visibilityState === "visible" && check(), 30000);
  await restore();
}

start();
