//! Where the cycles of a listing's program go, by function and source line.

use std::collections::{BTreeMap, HashMap};

/// What the code at an address belongs to.
#[derive(Clone, Default)]
struct Place {
    function: String,
    line: String,
}

/// Cycles charged to the places of a listing.
pub struct Profile {
    places: BTreeMap<u32, Place>,
    functions: HashMap<String, u64>,
    lines: HashMap<String, u64>,
}

impl Profile {
    /// Reads the labels and the `; file:line` comments of a listing whose
    /// lines start with an address in hexadecimal. `name` gives the function a
    /// label starts, if it starts one.
    pub fn new(listing: &str, name: impl Fn(&str) -> Option<String>) -> Profile {
        let mut places = BTreeMap::new();
        let mut here = Place::default();
        for line in listing.lines() {
            let mut words = line.split_whitespace();
            let address = words.next().and_then(|w| u32::from_str_radix(w, 16).ok());
            if let Some((_, at)) = line.split_once("; ")
                && at.contains(".rv:")
            {
                here.line = at.trim().to_owned();
            }
            let label = line.trim_end().strip_suffix(':');
            if let Some(function) = label
                .and_then(|l| l.split_whitespace().last())
                .and_then(&name)
            {
                here = Place {
                    line: function.clone(),
                    function,
                };
            }
            if let Some(address) = address {
                places.insert(address, here.clone());
            }
        }
        Profile {
            places,
            functions: HashMap::new(),
            lines: HashMap::new(),
        }
    }

    /// Charges `cycles` to the code at `pc`.
    pub fn charge(&mut self, pc: u32, cycles: u64) {
        if let Some((_, place)) = self.places.range(..=pc).next_back() {
            *self.functions.entry(place.function.clone()).or_default() += cycles;
            *self.lines.entry(place.line.clone()).or_default() += cycles;
        }
    }

    /// Prints the most expensive functions and lines, as cycles per frame.
    pub fn print(&self, frames: u64) {
        for (title, costs) in [("function", &self.functions), ("line", &self.lines)] {
            let mut order: Vec<_> = costs.iter().collect();
            order.sort_by_key(|(name, cost)| (std::cmp::Reverse(**cost), *name));
            println!("-- cycles per frame by {title}");
            for (name, cost) in order.iter().take(16) {
                println!("{:8}  {name}", *cost / frames);
            }
        }
    }
}
