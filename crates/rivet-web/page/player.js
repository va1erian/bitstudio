"use strict";
// Drives the game: time, keys, fingers, sound and the buttons below it.
const element = (id) => document.getElementById(id);
const bytes = (id) => Uint8Array.from(atob(element(id).textContent.trim()), (c) => c.charCodeAt(0));

const look = { crt: true, whole: true, ...remembered() };
let player, screen, clock, sound, context;
let muted = false;
let running = false;

function remembered() {
  try {
    return JSON.parse(localStorage.getItem("rivet-look")) ?? {};
  } catch {
    return {}; // storage can be forbidden
  }
}

function remember() {
  try {
    localStorage.setItem("rivet-look", JSON.stringify(look));
  } catch {
    // Then the choice lasts as long as the page.
  }
}

function fail(problem) {
  running = false;
  element("problem").textContent = `${problem?.message ?? problem}`;
  element("problem").hidden = false;
  element("begin").hidden = true;
}

// ---- Time ----

function frame(now) {
  if (!running) return;
  const due = clock.steps(now);
  try {
    for (let i = 0; i < due; i++) step();
    if (due > 0) screen.draw();
  } catch (problem) {
    fail(problem);
  }
  requestAnimationFrame(frame);
}

function step() {
  try {
    player.step();
  } finally {
    for (const line of player.log()) console.log(line);
  }
  const samples = player.sound();
  if (sound && !muted) sound.port.postMessage(samples, [samples.buffer]);
}

// Browsers allow sound only after a click or a key.
function begin() {
  if (running || !element("problem").hidden) return;
  element("begin").hidden = true;
  element("screen").focus();
  running = true;
  clock = new Clock(performance.now());
  requestAnimationFrame(frame);
  openSound().catch((problem) => console.warn("no sound:", problem));
}

async function openSound() {
  context = new AudioContext({ sampleRate: 48000, latencyHint: "interactive" });
  // Pages opened from a disk may not load a `blob:`, but they may load this.
  const code = encodeURIComponent(element("worklet").textContent);
  await context.audioWorklet.addModule(`data:text/javascript,${code}`);
  const speaker = new AudioWorkletNode(context, "speaker", { outputChannelCount: [2] });
  speaker.connect(context.destination);
  sound = speaker;
}

// The start of a touch does not count as a click yet, only its end, and phones
// stop the sound when the page was away. So whatever the player does wakes it.
function wakeSound() {
  if (context && context.state !== "running") context.resume().catch(() => {});
}

// ---- Keys and fingers ----

function listen() {
  addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    // A button that has the keyboard keeps Enter for itself.
    if (event.target.closest?.("footer button") && event.code === "Enter") return;
    // Nor is a key that a button got first a press in the game.
    if (event.repeat) {
      if (event.code !== "Tab") event.preventDefault();
      return;
    }
    if (event.code === "F2") toggle("crt");
    else if (event.code === "F3") toggle("whole");
    else if (player.key(event.code, true)) begin();
    else return;
    event.preventDefault();
  });
  addEventListener("keyup", (event) => {
    // macOS says nothing of keys that go up while Command is down.
    if (event.key === "Meta") player.release();
    else player.key(event.code, false);
  });
  for (const act of ["keydown", "pointerup", "click"]) addEventListener(act, wakeSound);
  addEventListener("blur", () => player.release());
  document.addEventListener("visibilitychange", () => {
    player.release();
    if (!document.hidden) wakeSound();
  });
  for (const button of document.querySelectorAll("#pad button")) hold(button);
  cross(element("cross"));
}

// Follows each finger, or the mouse, from its press on `area` until it lets go,
// wherever that is. `moved` gets the fingers that are down with their events.
function fingers(area, moved) {
  const down = new Map();
  const press = (event) => {
    event.preventDefault();
    area.setPointerCapture(event.pointerId);
    down.set(event.pointerId, event);
    moved(down);
    begin();
  };
  const slide = (event) => {
    if (!down.has(event.pointerId)) return;
    down.set(event.pointerId, event);
    moved(down);
  };
  const lift = (event) => {
    if (down.delete(event.pointerId)) moved(down);
  };
  area.addEventListener("pointerdown", press);
  area.addEventListener("pointermove", slide);
  for (const end of ["pointerup", "pointercancel", "lostpointercapture"]) {
    area.addEventListener(end, lift);
  }
  area.addEventListener("contextmenu", (event) => event.preventDefault());
}

function hold(button) {
  fingers(button, (down) => {
    button.classList.toggle("down", down.size > 0);
    player.key(button.dataset.key, down.size > 0);
  });
}

// A thumb may slide over the cross without letting go.
function cross(area) {
  fingers(area, (down) => {
    const box = area.getBoundingClientRect();
    const places = [...down.values()].map((event) => [
      ((event.clientX - box.left) / box.width) * 2 - 1,
      ((event.clientY - box.top) / box.height) * 2 - 1,
    ]);
    player.key("ArrowLeft", places.some(([x]) => x < -0.3));
    player.key("ArrowRight", places.some(([x]) => x > 0.3));
    player.key("ArrowUp", places.some(([, y]) => y < -0.3));
    player.key("ArrowDown", places.some(([, y]) => y > 0.3));
  });
}

// ---- The buttons below ----

function show() {
  element("crt").ariaPressed = look.crt;
  element("whole").ariaPressed = look.whole;
  element("sound").ariaPressed = !muted;
  screen.draw();
}

function toggle(name) {
  look[name] = !look[name];
  remember();
  show();
}

function buttons() {
  const click = (id, action) =>
    element(id).addEventListener("click", () => {
      action();
      element("screen").focus();
    });
  click("crt", () => toggle("crt"));
  click("whole", () => toggle("whole"));
  click("sound", () => {
    muted = !muted;
    show();
  });
  click("full", () => {
    if (document.fullscreenElement) document.exitFullscreen();
    else document.documentElement.requestFullscreen?.().catch(() => {});
  });
  element("full").hidden = !document.fullscreenEnabled;
  click("begin", begin);
  show();
}

try {
  wasm_bindgen.initSync({ module: bytes("program") });
  player = new wasm_bindgen.Player(bytes("game"));
  document.title = player.title();
  element("name").textContent = player.title();
  screen = new GameScreen(element("screen"), player, look);
  listen();
  buttons();
} catch (problem) {
  fail(problem);
}
