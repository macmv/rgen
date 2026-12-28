//! Icing placers: the last layer of decoration, placed once a chunk is final.
//!
//! See `IcingPlacer` for what that means.

mod bamboo;

pub use bamboo::{Bamboo, BambooClump};

mod clump;
mod fire;
mod scatter;
pub use fire::Fire;
mod spread;
pub use clump::{
  BeachGrassAndFerns, Clumps, DoubleClumps, DriedGrassClumps, DriedGrassColor, ElephantGrassClumps, GrassClumps,
  MixedGrassClumps,
};
pub use scatter::{DoubleScatter, Scatter};
pub use spread::Spread;

#[cfg(test)]
mod tests;

mod reeds;
pub use reeds::Reeds;

mod glasswort;
pub use glasswort::Glasswort;

mod mountain_snow;
pub use mountain_snow::ScatteredMountainSnow;
