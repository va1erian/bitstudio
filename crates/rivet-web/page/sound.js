// Plays what the game sends, on the browser's audio thread. The game's clock
// and the sound card's differ a little, so the speed is bent, as in
// `audio/resample.rs` of `rivet-machine`, to keep 50 ms in the queue, or as much as it
// is told to. This plays in exported games and, as `speaker.js`, in BitStudio's page,
// where the game runs in a worker with a port of its own to here.
const TARGET = 2400; // samples
const LONGEST = 9600;
const SIZE = 32768;
const MAX_BEND = 0.005;

class Speaker extends AudioWorkletProcessor {
  constructor() {
    super();
    // A ring of left and right samples; both counters only ever grow.
    this.ring = new Float32Array(SIZE * 2);
    this.written = 0;
    this.read = 0;
    this.playing = false;
    this.target = TARGET;
    // How many samples were wanted while there were none, and how many were told of.
    this.missing = 0;
    this.told = 0;
    this.ending = false;
    this.hear(this.port);
  }

  hear(port) {
    this.source = port;
    port.onmessage = ({ data }) => {
      if (data.port) this.hear(data.port);
      else if (data.target) this.target = Math.min(data.target, LONGEST);
      else if (data.end) this.ending = true;
      else this.add(data);
    };
  }

  get waiting() {
    return this.written - this.read;
  }

  add(block) {
    for (let i = 0; i < block.length; i += 2) {
      const at = (this.written++ % SIZE) * 2;
      this.ring[at] = block[i];
      this.ring[at + 1] = block[i + 1];
    }
    if (this.waiting > 2 * this.target) this.read = this.written - this.target;
    if (this.waiting >= this.target) this.playing = true;
  }

  process(_, [output]) {
    const left = output[0];
    const right = output[1] ?? left;
    const error = (this.waiting - this.target) / this.target;
    const speed = 1 + MAX_BEND * Math.min(Math.max(error, -1), 1);
    for (let i = 0; i < left.length; i++) {
      // After a gap the queue fills up a little first.
      if (this.waiting < 2) this.playing = false;
      if (!this.playing) {
        // Before the first samples come nothing is missing.
        if (this.read > 0 && !this.ending) this.missing += left.length - i;
        break;
      }
      const from = Math.floor(this.read);
      const weight = this.read - from;
      left[i] = this.between(from, 0, weight);
      right[i] = this.between(from, 1, weight);
      this.read += speed;
    }
    if (this.missing !== this.told) this.source.postMessage((this.told = this.missing));
    // A speaker that is done lets go of its thread.
    return !this.ending || this.playing;
  }

  between(from, side, weight) {
    const a = this.ring[(from % SIZE) * 2 + side];
    const b = this.ring[((from + 1) % SIZE) * 2 + side];
    return a + (b - a) * weight;
  }
}

registerProcessor("speaker", Speaker);
