"use strict";
// The page asks the studio every two seconds what is new, and draws only what has changed.

const main = document.getElementById("main");
const STEPS = [["interview", "Talk"], ["design", "Design"], ["approval", "Your OK"], ["build", "Build"], ["done", "Play"]];
const EVERY = 2000;
let shown = "";      // the game that is on the page
let parts = {};      // its parts, and what each was drawn from
let designPage = "";

async function ask(path, body) {
  const options = body === undefined ? {} : {
    method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body),
  };
  const answer = await fetch(path, options);
  const value = await answer.json();
  if (!answer.ok) throw new Error(value.problem);
  return value;
}

let toastTimer = 0;
function toast(text) {
  const box = document.getElementById("toast");
  box.textContent = text;
  box.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { box.hidden = true; }, 6000);
}

async function act(name, deed, body = {}) {
  try {
    await ask(`/api/games/${name}/${deed}`, body);
    await refresh();
    return true;
  } catch (error) {
    toast(error.message);
    return false;
  }
}

// Draws a part anew only if what it shows has changed, so that nothing jumps while one reads.
function part(name, value, draw) {
  const key = JSON.stringify(value);
  const old = parts[name];
  if (old && old.key === key) return;
  const node = draw();
  node.dataset.part = name;
  if (old) old.node.replaceWith(node);
  parts[name] = { key, node };
}

function writer(label, hint, send) {
  const box = make("textarea", { rows: 3, placeholder: hint, ariaLabel: hint, maxLength: 8000 });
  const button = make("button", { className: "main" }, label);
  const form = make("form", { className: "writer" }, box, button);
  form.onsubmit = async (event) => {
    event.preventDefault();
    if (!box.value.trim()) return;
    button.disabled = true;
    if (await send(box.value)) box.value = "";
    button.disabled = false;
  };
  box.onkeydown = (event) => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) form.requestSubmit();
  };
  return form;
}

function says(game) {
  if (game.busy) return game.doing;
  if (game.problem) return "Stopped";
  return { interview: "Your turn", design: "Stopped", approval: "Waits for your OK", build: "Stopped", done: "Done" }[game.stage];
}

// ---- all games

async function home() {
  const games = await ask("/api/games");
  if (shown !== "home") {
    shown = "home";
    parts = {};
    const wish = writer("Begin", "A lighthouse keeper who steers ships through a storm with a single beam. Ten minutes, dark blue and gold.", async (text) => {
      try {
        const game = await ask("/api/games", { text });
        location.hash = game.name;
        return true;
      } catch (error) {
        toast(error.message);
        return false;
      }
    });
    parts.games = { key: "", node: make("section") };
    main.replaceChildren(make("section", { className: "hello" },
      make("h1", {}, "What do you want to play?"),
      make("p", {}, "Say it in a sentence or two. A designer asks what is still open, and a small team builds it for the Mega Drive, the Super Nintendo, the PC and the browser."),
      wish), parts.games.node);
  }
  document.getElementById("where").textContent = "";
  part("games", games, () => make("section", { className: "cards" }, ...games.map((game) =>
    make("a", { className: "card", href: `#${game.name}` },
      game.shot ? make("img", { src: `/games/${game.name}/shots/${game.shot}`, alt: "" }) : make("div", { className: "blank" }),
      make("strong", {}, game.title),
      make("span", { className: game.problem ? "state bad" : "state" }, says(game),
        game.tasks ? ` · ${game.done} of ${game.tasks} tasks` : "")))));
}

// ---- one game

async function gamePage(name) {
  const game = await ask(`/api/games/${name}`);
  if (shown !== name) {
    shown = name;
    parts = {};
    designPage = "";
    const names = ["steps", "next", "chat", "play", "tasks", "shots", "design", "events"];
    for (const each of names) parts[each] = { key: "", node: make("section") };
    main.replaceChildren(make("div", { className: "game" }, ...names.map((each) => parts[each].node)));
  }
  document.getElementById("where").textContent = game.title;
  const { stage, busy, doing, problem } = game;
  const quiet = busy && game.events.length ? Math.floor((Date.now() / 1000 - game.events.at(-1).at) / 60) : 0;
  part("steps", [stage, busy, doing, problem, game.cost, game.tokens, quiet], () => steps(game, quiet));
  part("next", [stage, busy, game.pages.includes("brief.md")], () => next(game));
  part("chat", [game.chat, busy && stage], () => chat(game));
  // Never under the hands of somebody who plays: checks end every few minutes.
  if (!parts.play.node.querySelector("iframe")) part("play", [game.release, stage === "done"], () => play(game));
  part("facts", [...game.sizes, ...(game.notes ?? [])], () => facts(game));
  part("tasks", game.tasks, () => tasks(game));
  part("shots", [game.shots, game.tasks.map((task) => task.glimpse)], () => shots(game));
  part("design", [game.pages, stage, busy], () => design(game));
  part("events", game.events, () => events(game));
}

function steps(game, quiet) {
  const now = STEPS.findIndex(([stage]) => stage === game.stage);
  return make("section", { className: "steps" },
    make("ol", {}, ...STEPS.map(([stage, name], at) => make("li", {
      className: at < now || stage === "done" && now === at ? "past" : at === now ? "now" : "",
    }, name))),
    make("p", { className: "status", ariaLive: "polite" }, game.busy ? make("i", { className: "pulse" }) : null, says(game),
      // A model writes a long page in silence.
      quiet > 0 ? make("small", {}, `at it for ${quiet} min without a word`) : null,
      make("span", { className: "cost" }, `${game.cost.toFixed(2)} $ · ${(game.tokens / 1e6).toFixed(1)} M tokens`)),
    game.problem ? make("pre", { className: "problem" }, game.problem) : null);
}

function next(game) {
  const button = (label, deed, kind = "main") => make("button", { className: kind, onclick: () => act(game.name, deed) }, label);
  if (game.busy) return make("section", { className: "next" }, button("Stop", "stop", "quiet"));
  if (game.stage === "interview" && !game.pages.includes("brief.md")) return make("section");
  const label = { interview: "Write the design", design: "Try again", approval: "Build this game", build: "Go on" }[game.stage];
  return make("section", { className: "next" }, label ? button(label, "go-on") : null);
}

function chat(game) {
  const talks = game.stage === "interview" || game.stage === "approval";
  const hint = game.stage === "approval" ? "What should be different?" : "Your answer";
  const list = make("div", { className: "talk" }, ...game.chat.map((line) =>
    make("div", { className: `line ${line.who}` }, markdown(line.text, null))));
  if (game.busy && talks) list.append(make("div", { className: "line designer waits" }, "…"));
  setTimeout(() => { list.scrollTop = list.scrollHeight; });
  return make("section", { className: "chat" }, make("h2", {}, "The designer"), list,
    talks && !game.busy ? writer("Send", hint, (text) => act(game.name, "say", { text })) : null);
}

function play(game) {
  if (!game.release.length) return make("section");
  const base = `/games/${game.name}/release/`;
  parts.facts = { key: "", node: make("ul") };
  const holder = make("div", { className: "screen" });
  const start = make("button", { className: "main" }, game.stage === "done" ? "Play" : "Play it as it is now");
  const again = make("button", { hidden: true }, "Start again with the newest version");
  start.onclick = again.onclick = () => {
    again.hidden = false;
    holder.replaceChildren(make("iframe", {
      src: `${base}play.html`, title: game.title, allow: "gamepad; fullscreen; autoplay",
    }));
  };
  if (game.release.includes("play.html")) holder.append(start);
  const kinds = { md: "Mega Drive", sfc: "Super Nintendo", rvx: "PC" };
  return make("section", { className: "play" }, make("h2", {}, "The game"), holder, again,
    make("p", { className: "files" }, ...game.release.filter((file) => file !== "play.html").map((file) =>
      make("a", { href: base + file, download: file }, kinds[file.split(".").pop()] ?? file)),
      make("a", { href: `/games/${game.name}/project.zip`, download: "", title: "Code, pictures, sound, tests and design, to go on with in BitStudio" }, "Rivet project")),
    parts.facts.node);
}

function facts(game) {
  return make("ul", { className: "facts" }, ...[...game.sizes, ...(game.notes ?? [])].map((line) => make("li", {}, line)));
}

function tasks(game) {
  if (!game.tasks.length) return make("section");
  const words = { waiting: "waits", working: "in work", done: "done", blocked: "stuck" };
  return make("section", { className: "tasks" }, make("h2", {}, "The team"), ...game.tasks.map((task) =>
    make("details", { className: task.status },
      make("summary", {}, make("b", {}, words[task.status]), ` ${task.title} `, make("small", {}, task.role)),
      make("p", {}, task.goal),
      make("ul", {}, ...task.done.map((line) => make("li", {}, line))),
      task.problem && task.status !== "done" ? make("pre", { className: "problem" }, task.problem) : null,
      task.said ? make("div", { className: "said" }, markdown(task.said, null)) : null,
      make("small", {}, `${task.rounds} rounds, ${task.cost.toFixed(2)} $`))));
}

function shots(game) {
  const tries = game.tasks.filter((task) => task.glimpse);
  if (!game.shots.length && !tries.length) return make("section");
  const picture = (file, about) => make("img", {
    src: `/games/${game.name}/shots/${file}`, alt: about, title: about, loading: "lazy",
  });
  const sets = Map.groupBy(game.shots, (shot) => shot.file.split("/")[0]);
  return make("section", { className: "shots" }, make("h2", {}, "How it grows"),
    tries.length ? make("figure", {}, make("figcaption", {}, "What they are trying right now"),
      make("div", { className: "strip" }, ...tries.map((task) => picture(task.glimpse, task.title)))) : "",
    ...[...sets.values()].reverse().map((set) => make("figure", { className: set[0].good ? "" : "draft" },
      make("figcaption", {}, set[0].what, set[0].good ? "" : " (did not pass yet)"),
      make("div", { className: "strip" }, ...set.map((shot) => picture(shot.file, shot.caption))))));
}

function design(game) {
  if (!game.pages.length) return make("section");
  const text = make("article");
  const tabs = make("nav", {});
  const open = async (page) => {
    designPage = page;
    for (const tab of tabs.children) tab.setAttribute("aria-pressed", tab.dataset.page === page);
    const answer = await fetch(`/games/${game.name}/design/${page}`);
    text.replaceChildren(answer.ok ? markdown(await answer.text(), open) : "This page is not there.");
  };
  for (const page of game.pages) {
    const tab = make("button", { onclick: () => open(page) }, page.replace(".md", "").replace("README", "overview").replace("_", " "));
    tab.dataset.page = page;
    tabs.append(tab);
  }
  open(game.pages.includes(designPage) ? designPage : game.pages.includes("README.md") ? "README.md" : game.pages[0]);
  return make("section", { className: "design" }, make("h2", {}, "The design"), tabs, text);
}

function events(game) {
  const old = parts.events.node.querySelector?.("details");
  return make("section", { className: "events" }, make("details", { open: old?.open ?? false },
    make("summary", {}, "What just happened"),
    make("ol", {}, ...game.events.slice(-80).reverse().map((event) => make("li", {},
      make("time", {}, new Date(event.at * 1000).toLocaleTimeString()), make("b", {}, event.who), event.text)))));
}

// ---- always

async function refresh() {
  const name = location.hash.slice(1);
  try {
    await (name ? gamePage(name) : home());
    document.body.classList.remove("away");
  } catch (error) {
    if (error instanceof TypeError) document.body.classList.add("away");
    else toast(error.message);
  }
}

async function always() {
  await refresh();
  setTimeout(always, EVERY);
}

window.addEventListener("hashchange", refresh);
always();
