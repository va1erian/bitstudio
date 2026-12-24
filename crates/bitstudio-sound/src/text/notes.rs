//! The words of `notes`, which are the steps of a track.

use std::ops::Range;

/// Lets the note before go.
const REST: &str = ".";
/// Lets it go on.
const HOLD: &str = "-";
const BAR: &str = "|";

/// The steps of a track as words, and the text they come from. Changing them
/// changes only their own words in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notes {
    text: String,
    words: Vec<String>,
}

/// The places of the steps in a text.
fn places(text: &str) -> Vec<Range<usize>> {
    let start = |word: &str| word.as_ptr() as usize - text.as_ptr() as usize;
    let words = text.split_whitespace().filter(|word| *word != BAR);
    words.map(|w| start(w)..start(w) + w.len()).collect()
}

impl Notes {
    /// Reads the text of `notes`.
    pub fn new(text: &str) -> Notes {
        let words = places(text).into_iter().map(|p| text[p].to_owned());
        Notes {
            text: text.to_owned(),
            words: words.collect(),
        }
    }

    /// The steps.
    pub fn words(&self) -> &[String] {
        &self.words
    }

    /// Whether `step` goes on with the note before.
    fn holds(&self, step: usize) -> bool {
        self.words.get(step).is_some_and(|word| word == HOLD)
    }

    /// Whether `step` strikes a note.
    pub fn strikes(&self, step: usize) -> bool {
        self.words.get(step).is_some_and(|w| w != HOLD && w != REST)
    }

    /// The steps that the note struck at `step` lasts.
    pub fn length(&self, step: usize) -> usize {
        let held = (step + 1..self.words.len()).take_while(|s| self.holds(*s));
        1 + held.count()
    }

    /// Makes `steps` silent. A note that comes in from before ends there, and
    /// what they struck does not go on after them.
    pub fn clear(&mut self, steps: Range<usize>) {
        let end = steps.end.min(self.words.len());
        let mut after = end;
        while self.holds(after) {
            after += 1;
        }
        for word in self.words.iter_mut().take(after).skip(steps.start) {
            REST.clone_into(word);
        }
    }

    /// Strikes `word` at `step` for `length` steps, over what is there. The
    /// track becomes longer if it must.
    pub fn strike(&mut self, step: usize, length: usize, word: &str) {
        let end = step + length.max(1);
        if end > self.words.len() {
            self.resize(end);
        }
        self.clear(step..end);
        word.clone_into(&mut self.words[step]);
        for held in &mut self.words[step + 1..end] {
            HOLD.clone_into(held);
        }
    }

    /// Ends the track after `count` steps; new ones are silent.
    pub fn resize(&mut self, count: usize) {
        self.words.resize(count.max(1), REST.to_owned());
    }

    /// Puts `words` in place of what is from `step` on.
    pub fn paste(&mut self, step: usize, words: &[String]) {
        let end = step + words.len();
        if end > self.words.len() {
            self.resize(end);
        }
        self.clear(step..end);
        self.words[step..end].clone_from_slice(words);
    }

    /// Gives the notes struck in `steps` other words; `None` leaves one alone.
    pub fn respell(&mut self, steps: Range<usize>, other: impl Fn(&str) -> Option<String>) {
        let end = steps.end.min(self.words.len());
        for step in steps.start.min(end)..end {
            if self.strikes(step)
                && let Some(word) = other(&self.words[step])
            {
                self.words[step] = word;
            }
        }
    }

    /// The first step of the note that sounds at `step`.
    pub fn struck(&self, step: usize) -> Option<usize> {
        let start = (0..=step).rev().find(|step| !self.holds(*step))?;
        self.strikes(start).then_some(start)
    }

    /// The text of the steps, in which those that did not change are where they
    /// were. New ones at the end go on with bars as long as the first.
    pub fn text(&self) -> String {
        let places = places(&self.text);
        let mut text = String::new();
        let mut at = 0;
        for (place, word) in places.iter().zip(&self.words) {
            text += &self.text[at..place.start];
            text += word;
            at = place.end;
        }
        if self.words.len() >= places.len() {
            let bar = self.bar();
            for (step, word) in self.words.iter().enumerate().skip(places.len()) {
                if bar.is_some_and(|bar| step > 0 && step % bar == 0) {
                    text += " |";
                }
                if !text.is_empty() {
                    text += " ";
                }
                text += word;
            }
            text += &self.text[at..];
        }
        text
    }

    /// The steps before the first bar line.
    fn bar(&self) -> Option<usize> {
        let mut bars = self.text.split(['|', '\n']).map(|bar| places(bar).len());
        let first = bars.find(|count| *count > 0)?;
        (first < places(&self.text).len()).then_some(first)
    }

    /// The same steps with a bar line after every `bar` of them and a new line
    /// after every `bars` bars, each beginning with `indent`.
    pub fn laid_out(&self, bar: usize, bars: usize, indent: &str) -> String {
        let (bar, bars) = (bar.max(1), bars.max(1));
        let lines = self.words.chunks(bar * bars).map(|line| {
            let line: Vec<String> = line.chunks(bar).map(|bar| bar.join(" ")).collect();
            line.join(" | ")
        });
        let lines: Vec<String> = lines.collect();
        lines.join(&format!(" |\n{indent}"))
    }

    /// The steps in a bar and the bars in a line, as they are now or as they
    /// could be.
    pub fn layout(&self) -> (usize, usize) {
        let line = self.text.lines().next().unwrap_or_default();
        let bars = line.split(BAR).filter(|bar| !places(bar).is_empty());
        let more = self.text.contains('\n');
        let bars = if more { bars.count() } else { 4 };
        (self.bar().unwrap_or(8), bars.max(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(text: &str, change: impl FnOnce(&mut Notes)) -> String {
        let mut notes = Notes::new(text);
        change(&mut notes);
        notes.text()
    }

    #[test]
    fn a_note_takes_the_place_of_what_was_there() {
        let text = "C4 - - . |  E4\n -  - G4";
        assert_eq!(
            after(text, |n| n.strike(1, 1, "D4")),
            "C4 D4 . . |  E4\n -  - G4"
        );
        assert_eq!(
            after(text, |n| n.strike(3, 2, "D4")),
            "C4 - - D4 |  -\n .  . G4"
        );
        assert_eq!(after(text, |n| n.clear(4..5)), "C4 - - . |  .\n .  . G4");
        assert_eq!(
            after(text, |n| n.strike(0, 2, "B3")),
            "B3 - . . |  E4\n -  - G4"
        );
        assert_eq!(Notes::new(text).length(4), 3);
        assert_eq!(after(text, |_| {}), text);
    }

    #[test]
    fn a_longer_track_goes_on_with_its_bars() {
        assert_eq!(
            after("C4 . | D4 . ", |n| n.strike(5, 2, "E4")),
            "C4 . | D4 . | . E4 | - "
        );
        assert_eq!(after("C4 .", |n| n.resize(3)), "C4 . .");
        assert_eq!(after("C4 . | D4 .", |n| n.resize(2)), "C4 .");
        assert_eq!(after("", |n| n.strike(1, 1, "C4")), ". C4");
        let steps = ["E4", "-"].map(str::to_owned);
        assert_eq!(after("C4 - - -", |n| n.paste(1, &steps)), "C4 E4 - .");
    }

    #[test]
    fn notes_are_found_and_given_other_words() {
        let notes = Notes::new("- C4 - . kick -");
        let struck: Vec<_> = (0..6).map(|step| notes.struck(step)).collect();
        assert_eq!(struck, [None, Some(1), Some(1), None, Some(4), Some(4)]);
        let up = |word: &str| (word == "C4").then(|| "D4".to_owned());
        assert_eq!(
            after("C4 - | C4 kick", |n| n.respell(1..9, up)),
            "C4 - | D4 kick"
        );
    }

    #[test]
    fn bars_are_laid_out_again() {
        let notes = Notes::new("C4 | . . D4 - . E4");
        assert_eq!(notes.laid_out(2, 2, "  "), "C4 . | . D4 |\n  - . | E4");
        assert_eq!(Notes::new(&notes.laid_out(3, 1, "")).words(), notes.words());
        assert_eq!(Notes::new(&notes.laid_out(2, 2, " ")).layout(), (2, 2));
        assert_eq!(Notes::new("C4 . . .").layout(), (8, 4));
    }
}
