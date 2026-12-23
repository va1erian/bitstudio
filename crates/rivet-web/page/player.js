"use strict";
// Drives the game: time, keys, fingers, sound and the buttons below it.
const RATE = 60;
const element = (id) => document.getElementById(id);
const bytes = (id) => Uint8Array.from(atob(element(id).textContent.trim()), (c) => c.charCodeAt(0));

const look = { crt: true, whole: true, ...remembered() };
let player, screen, sound;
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

let last, owed;

function frame(now) {
  if (!running) return;
  const passed = Math.min((now - last) / 1000, 0.1) * RATE;
  last = now;
  // On a display of about 60 Hz every picture shows one step.
  owed = Math.abs(passed - 1) < 0.1 ? 1 : owed + passed;
  try {
    const due = owed >= 1;
    for (; owed >= 1; owed--) step();
    if (due || screen.changed) screen.draw(look);
  } catch (problem) {
    fail(problem);
  }
  requestAnimationFrame(frame);
}

function step() {
  player.step();
  for (const line of player.log()) console.log(line);
  const samples = player.sound();
  if (sound && !muted) sound.port.postMessage(samples, [samples.buffer]);
}

// Browsers allow sound only after a click or a key.
function begin() {
  if (running || !element("problem").hidden) return;
  element("begin").hidden = true;
  element("screen").focus();
  running = true;
  last = performance.now();
  owed = 0;
  requestAnimationFrame(frame);
  openSound().catch((problem) => console.warn("no sound:", problem));
}

async function openSound() {
  const context = new AudioContext({ sampleRate: 48000, latencyHint: "interactive" });
  // Pages opened from a disk may not load a `blob:`, but they may load this.
  const code = encodeURIComponent(element("worklet").textContent);
  await context.audioWorklet.addModule(`data:text/javascript,${code}`);
  const speaker = new AudioWorkletNode(context, "speaker", { outputChannelCount: [2] });
  speaker.connect(context.destination);
  sound = speaker;
  // Phones stop the sound when the page was away.
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) context.resume();
  });
  await context.resume();
}

// ---- Keys and fingers ----

function listen() {
  addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    // A button that has the keyboard keeps Enter for itself.
    if (event.target.closest?.("footer button") && event.code === "Enter") return;
    if (event.code === "F2") toggle("crt");
    else if (event.code === "F3") toggle("whole");
    else if (player.key(event.code, true)) begin();
    else return;
    event.preventDefault();
  });
  addEventListener("keyup", (event) => player.key(event.code, false));
  addEventListener("blur", () => player.release());
  document.addEventListener("visibilitychange", () => player.release());
  for (const button of document.querySelectorAll("#pad button")) hold(button);
  cross(element("cross"));
}

function hold(button) {
  const set = (down) => (event) => {
    event.preventDefault();
    button.classList.toggle("down", down);
    player.key(button.dataset.key, down);
    if (down) begin();
  };
  button.addEventListener("pointerdown", set(true));
  for (const end of ["pointerup", "pointercancel"]) button.addEventListener(end, set(false));
  button.addEventListener("contextmenu", (event) => event.preventDefault());
}

// A thumb may slide over the cross without letting go.
function cross(area) {
  const press = (x, y) => {
    player.key("ArrowLeft", x < -0.3);
    player.key("ArrowRight", x > 0.3);
    player.key("ArrowUp", y < -0.3);
    player.key("ArrowDown", y > 0.3);
  };
  const follow = (event) => {
    event.preventDefault();
    if (event.type === "pointerdown") {
      area.setPointerCapture(event.pointerId);
      begin();
    } else if (!area.hasPointerCapture(event.pointerId)) return;
    const box = area.getBoundingClientRect();
    press(
      ((event.clientX - box.left) / box.width) * 2 - 1,
      ((event.clientY - box.top) / box.height) * 2 - 1,
    );
  };
  area.addEventListener("pointerdown", follow);
  area.addEventListener("pointermove", follow);
  for (const end of ["pointerup", "pointercancel"]) area.addEventListener(end, () => press(0, 0));
}

// ---- The buttons below ----

function show() {
  element("crt").ariaPressed = look.crt;
  element("whole").ariaPressed = look.whole;
  element("sound").ariaPressed = !muted;
  if (screen) screen.changed = true;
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
  screen = new GameScreen(element("screen"), player);
  listen();
  buttons();
} catch (problem) {
  fail(problem);
}
