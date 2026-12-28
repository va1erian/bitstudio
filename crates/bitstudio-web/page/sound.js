// Plays what comes through the ports that the program hands out, each by a speaker of
// its own on the browser's audio thread.
let speakers;

// Now, as the server may have another version when it is needed.
const speaker = fetch(new URL("speaker.js" + new URL(import.meta.url).search, import.meta.url))
  .then(async (answer) => {
    if (!answer.ok) throw new Error(`speaker.js: ${answer.status}`);
    return URL.createObjectURL(new Blob([await answer.text()], { type: "text/javascript" }));
  });
// Whoever wants to hear something is told.
speaker.catch(() => {});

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
  return speaker.then((code) => context.audioWorklet.addModule(code)).then(() => context);
}

export function speak(port) {
  speakers ??= open();
  speakers.then((context) => {
    const speaker = new AudioWorkletNode(context, "speaker", { outputChannelCount: [2] });
    speaker.connect(context.destination);
    speaker.port.postMessage({ port }, [port]);
  }).catch((problem) => console.warn("no sound:", problem));
}
