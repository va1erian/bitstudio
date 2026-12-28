// Plays what comes through the ports that the program hands out, each by a speaker of
// its own on the browser's audio thread.
let speakers;

function open() {
  const context = new AudioContext({ sampleRate: 48000, latencyHint: "interactive" });
  // Browsers allow sound only after a click or a key.
  const wake = () => {
    if (context.state !== "running") context.resume().catch(() => {});
  };
  for (const act of ["keydown", "pointerup", "click"]) {
    addEventListener(act, wake, { capture: true });
  }
  wake();
  const code = new URL("speaker.js" + new URL(import.meta.url).search, import.meta.url);
  return context.audioWorklet.addModule(code).then(() => context);
}

export function speak(port) {
  speakers ??= open();
  speakers.then((context) => {
    const speaker = new AudioWorkletNode(context, "speaker", { outputChannelCount: [2] });
    speaker.connect(context.destination);
    speaker.port.postMessage({ port }, [port]);
  }).catch((problem) => console.warn("no sound:", problem));
}
