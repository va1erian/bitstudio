// Opens BitStudio in the page: loads the program, the fonts and the files, and gives
// the program what only a page can do. Everything is fetched with the version that this
// was fetched with, so that parts of two versions never meet. The server only has the
// newest version: what is needed later is fetched now, too.
const version = new URL(import.meta.url).search;
const at = (name) => new URL(name + version, import.meta.url);

// The address of a copy of a script in this page.
async function script(name) {
  return URL.createObjectURL(new Blob([await bytes(name)], { type: "text/javascript" }));
}

const [[glue, { default: load, ...studio }], work, storage, { speak }, contents] = await Promise.all([
  script("bitstudio_web.js").then(async (glue) => [glue, await import(glue)]),
  script("worker.js"),
  import(at("storage.js")),
  import(at("sound.js")),
  fetch(at("contents.json")).then((answer) => answer.json()),
]).catch((problem) => {
  tell(`BitStudio cannot be loaded: ${problem.message ?? problem}\nLoad the page again.`);
  throw problem;
});

function tell(text, over = false) {
  const notice = document.getElementById("notice");
  notice.hidden = !text;
  notice.classList.toggle("over", over);
  document.getElementById("text").textContent = text;
}

// Says something that the user can close again and work on.
function warn(text) {
  const warning = document.getElementById("warning");
  warning.firstElementChild.textContent = text;
  warning.lastElementChild.onclick = () => { warning.hidden = true; };
  warning.hidden = false;
}

async function bytes(name) {
  const answer = await fetch(at(name));
  if (!answer.ok) throw new Error(`${name} cannot be loaded (${answer.status})`);
  return new Uint8Array(await answer.arrayBuffer());
}

async function program() {
  const answer = await fetch(at("bitstudio_web_bg.wasm"));
  if (!answer.ok) throw new Error(`the program cannot be loaded (${answer.status})`);
  return WebAssembly.compileStreaming(answer.clone()).catch(async () =>
    // A server that does not call it `application/wasm`.
    WebAssembly.compile(await answer.arrayBuffer()));
}

// Starts a worker. Whatever it is sent before the program runs waits in `worker.js`.
function starter(module) {
  return (role) => {
    const worker = new Worker(work, { type: "module", name: role });
    worker.postMessage({ glue, module, role });
    return worker;
  };
}

// Puts in the examples that are new, and returns which. One that the user has changed
// stays as it is, and one that cannot be loaded comes with the next visit.
async function examples() {
  const names = Object.entries(contents.examples);
  const put = await Promise.all(names.map(async ([name, hash]) => {
    const folder = `/projects/${name}`;
    if (!storage.outdated(name, hash, studio.has(folder))) return [];
    try {
      studio.refresh(await bytes(`examples/${name}.zip`), folder);
      return [[name, hash]];
    } catch (problem) {
      console.warn("an example is missing:", problem);
      return [];
    }
  }));
  return put.flat();
}

// Only exporting a game needs these, so that nothing waits for them.
async function players() {
  for (const name of contents.players) {
    studio.put(`/players/${name}`, await bytes(name));
  }
}

function crashed(why) {
  tell(`BitStudio has crashed. What was saved is kept: load the page again.\n\n${why}`, true);
}

// The project that the address asks for, if there is one: `?open=bricks`.
function wanted() {
  const name = new URLSearchParams(location.search).get("open");
  return name && /^[\w-]+$/.test(name) ? `/projects/${name}` : undefined;
}

// For the page's tests, and for whoever looks for a mistake in the browser's console.
globalThis.bitstudio = studio;

async function main() {
  if (!(await storage.alone())) {
    tell("BitStudio is open in another tab. This one goes on when that is closed.");
    await storage.turn();
  }
  tell("Loading…");
  const [module, fonts, files] = await Promise.all([
    program(), Promise.all(contents.fonts.map(bytes)), storage.open(warn),
  ]);
  await load({ module_or_path: module });
  // The first is that of the window.
  fonts.forEach((font) => studio.font(font));
  files.forEach(([path, contents]) => studio.put(path, contents ?? undefined));
  studio.stored();
  const put = await examples();
  const recent = Object.keys(contents.examples).map((name) => `/projects/${name}`)
    .filter(studio.has);
  studio.first(recent);
  tell("");
  studio.start(starter(module), storage.keep, speak, crashed, wanted());
  // That has stored their files.
  put.forEach(([name, hash]) => storage.installed(name, hash));
  storage.watch();
  players().catch((problem) => console.warn("games cannot be exported:", problem));
}

main().catch((problem) => {
  console.error(problem);
  tell(`BitStudio cannot start: ${problem.message ?? problem}`, true);
});
