//! Whether what is in video memory together fits there.

use super::Packer;
use super::area::Area;
use crate::AssetError;

/// A sheet's name, stages and number of tiles, for errors.
pub(super) type Size<'a> = (&'a str, u32, usize);

/// Checks that every stage fits.
pub(super) struct Budget<'a> {
    pub packer: &'a Packer,
}

impl Budget<'_> {
    /// Fails if a stage uses more than `limit` tiles of `area`, naming the
    /// largest sheets of the one that uses most.
    pub fn check(
        &self,
        area: &Area,
        sizes: &[Size],
        limit: usize,
        what: &str,
    ) -> Result<(), AssetError> {
        let stages = 0..self.packer.stage_count();
        let worst = stages.max_by_key(|&s| area.end(s)).unwrap_or(0);
        let used = area.end(worst);
        if used <= limit {
            return Ok(());
        }
        let mut largest: Vec<&Size> = sizes.iter().filter(|s| s.1 >> worst & 1 == 1).collect();
        largest.sort_by_key(|(_, _, tiles)| std::cmp::Reverse(*tiles));
        let list: Vec<String> = largest
            .iter()
            .take(3)
            .map(|(name, _, tiles)| format!("`{name}` ({tiles} tiles)"))
            .collect();
        let place = self.packer.stages.get(worst);
        let place = place.map_or(String::new(), |s| format!(" in stage `{}`", s.name));
        Err(AssetError::new(format!(
            "{} tiles too many for {what}, which holds {limit}{place}; the largest sheets are {}",
            used - limit,
            list.join(", ")
        )))
    }
}
