//! Constant time features for enabling/disabling things in the world
//! generation.
//!
//! These are mostly for testing, or for new features that are in progress.

/// Removes all chunks from 0-8 on the X axis, which gives a side view of all
/// the ores in a chunk.
pub const DEBUG_ORES: bool = false;

/// Enables village generation.
pub const VILLAGES: bool = false;

/// Override the entire world to be a single biome (the blank biome).
/// In table.rs To change the biome, modify the biome_categories macro, and
/// change the blank biome composition
pub const BIOME_OVERRIDE: bool = false;

/// Replaces everything with a superflat world.
pub const SUPERFLAT: bool = false;
