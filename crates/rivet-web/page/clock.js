"use strict";
// Says how many steps of the game a picture of the display is worth.
class Clock {
  constructor(now) {
    this.last = now;
    this.owed = 0;
  }

  // `now` is in milliseconds. After a pause the game goes on where it was.
  steps(now) {
    const passed = Math.min((now - this.last) / 1000, 0.1) * 60;
    this.last = now;
    this.owed += passed;
    // On a display of about 60 Hz every picture shows one step, until the
    // display is more than half a step ahead or behind. Rounding alone would
    // stutter around the half.
    const steady = Math.abs(passed - 1) < 0.25 && Math.abs(this.owed - 1) < 0.6;
    const due = steady ? 1 : Math.max(Math.round(this.owed), 0);
    this.owed -= due;
    return due;
  }
}
