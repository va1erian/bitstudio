// Plays what the game sends, on the browser's audio thread. The game's clock
// and the sound card's differ a little, so the speed is bent, as in
// `audio/resample.rs` of `rivet-machine`, to keep 50 ms in the queue.
const TARGET = 2400; // samples
const FULL = 4800;
const SIZE = 8192;
const MAX_BEND = 0.005;

class Speaker extends AudioWorkletProcessor {
  constructor() {
    super();
    // A ring of left and right samples; both counters only ever grow.
    this.ring = new Float32Array(SIZE * 2);
    this.written = 0;
    this.read = 0;
    this.playing = false;
    this.port.onmessage = ({ data }) => this.add(data);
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
    if (this.waiting > FULL) this.read = this.written - TARGET;
    if (this.waiting >= TARGET) this.playing = true;
  }

  process(_, [output]) {
    const left = output[0];
    const right = output[1] ?? left;
    const error = (this.waiting - TARGET) / TARGET;
    const speed = 1 + MAX_BEND * Math.min(Math.max(error, -1), 1);
    for (let i = 0; i < left.length; i++) {
      // After a gap the queue fills up a little first.
      if (this.waiting < 2) this.playing = false;
      if (!this.playing) break;
      const from = Math.floor(this.read);
      const weight = this.read - from;
      left[i] = this.between(from, 0, weight);
      right[i] = this.between(from, 1, weight);
      this.read += speed;
    }
    return true;
  }

  between(from, side, weight) {
    const a = this.ring[(from % SIZE) * 2 + side];
    const b = this.ring[((from + 1) % SIZE) * 2 + side];
    return a + (b - a) * weight;
  }
}

registerProcessor("speaker", Speaker);
