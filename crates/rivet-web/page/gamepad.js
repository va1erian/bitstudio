"use strict";
// Reads game controllers. They have no events, so the page asks before each
// step. A browser shows one only once a button on it was pressed.

// The controllers plugged in, each as what `Player.controller` takes.
function controllers() {
  let found;
  try {
    found = navigator.getGamepads?.() ?? [];
  } catch {
    return []; // a frame around the page can forbid them
  }
  return [...found].filter((pad) => pad?.connected).map((pad) => ({
    index: pad.index,
    buttons: pad.buttons.reduce(
      (bits, button, i) => (button.pressed && i < 32 ? bits | (1 << i) : bits), 0) >>> 0,
    x: pad.axes[0] ?? 0,
    y: pad.axes[1] ?? 0,
  }));
}

// Calls `pressed` once a button of any controller is down. Before the game runs
// nothing else asks.
function awaitController(running, pressed) {
  const look = () => {
    if (running()) return;
    if (controllers().some((pad) => pad.buttons !== 0)) pressed();
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
}
