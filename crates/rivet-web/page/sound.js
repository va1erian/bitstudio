// Plays what the game sends, on the browser's audio thread. The game's clock
// and the sound card's differ a little, so the queue is kept short: too much
// sound is skipped, and after a gap it fills up a little first.
const FULL = 9600; // values: 100 ms of pairs
const READY = 3200;

class Speaker extends AudioWorkletProcessor {
  constructor() {
    super();
    this.blocks = [];
    this.waiting = 0;
    this.at = 0;
    this.playing = false;
    this.port.onmessage = ({ data }) => this.add(data);
  }

  add(block) {
    this.blocks.push(block);
    this.waiting += block.length;
    while (this.waiting > FULL && this.blocks.length > 1) this.drop();
    if (this.waiting >= READY) this.playing = true;
  }

  drop() {
    this.waiting -= this.blocks.shift().length - this.at;
    this.at = 0;
  }

  process(_, [output]) {
    const left = output[0];
    const right = output[1] ?? left;
    for (let i = 0; i < left.length && this.playing; i++) {
      const block = this.blocks[0];
      left[i] = block[this.at];
      right[i] = block[this.at + 1];
      this.at += 2;
      this.waiting -= 2;
      if (this.at === block.length) {
        this.blocks.shift();
        this.at = 0;
        this.playing = this.blocks.length > 0;
      }
    }
    return true;
  }
}

registerProcessor("speaker", Speaker);
