use core::fmt;
use std::collections::HashMap;

use rgen_base::{
  Biome, BiomeId, BlockData, BlockId, BlockKind, Chunk, ChunkCache, ChunkPos, Pos, PropMapOwned,
  PropType, PropValueOwned, StateId, block_kind,
};

mod block;
mod cached;
mod gc;
mod info;
mod region;

pub use block::UndoError;
pub use cached::CachedWorld;
pub use info::{BiomeInfoSupplier, BlockInfoSupplier};
pub use region::Region;

#[cfg_attr(feature = "inspector", allow(unused_imports))]
#[macro_use]
extern crate log;

pub struct Context {
  pub seed:   u64,
  pub blocks: BlockInfoSupplier,
  pub biomes: BiomeInfoSupplier,
}

impl Context {
  /*
  pub fn new_test(seed: u64) -> Self {
    Context { seed, blocks: Blocks::test_blocks(), biomes: Biomes::test_blocks() }
  }
  */
  pub fn new_test(seed: u64) -> Self {
    let mut blocks = BlockInfoSupplier::default();
    for kind in BlockKind::ALL {
      blocks.lookup.insert(*kind, BlockId(*kind as u16));

      let mut prop_types = HashMap::new();
      let mut prop_values = [const { PropMapOwned::empty() }; 16];
      #[allow(clippy::single_match)]
      match kind {
        block_kind![log] => {
          prop_types.insert(
            "axis".to_string(),
            PropType::Enum(vec!["x".to_string(), "y".to_string(), "z".to_string()]),
          );
          prop_values[0].insert_if_unset("axis".into(), PropValueOwned::Enum("x".into()));
          prop_values[1].insert_if_unset("axis".into(), PropValueOwned::Enum("y".into()));
          prop_values[2].insert_if_unset("axis".into(), PropValueOwned::Enum("z".into()));
        }
        _ => {}
      };

      blocks.info.insert(
        BlockId(*kind as u16),
        BlockData {
          name: String::new(),
          block: Some(*kind),
          default_meta: 0,
          prop_types,
          prop_values,
        },
      );
    }

    let mut biomes = BiomeInfoSupplier::default();
    for kind in Biome::ALL {
      biomes.lookup.insert(*kind, BiomeId(*kind as u8));
    }

    Context { seed, blocks, biomes }
  }
}

pub trait Generator {
  fn generate_base(&self, ctx: &Context, chunk: &mut Chunk, pos: ChunkPos);
  fn decorate(&self, world: &mut PartialWorld, pos: ChunkPos);

  /// Places the last layer of decorations on a chunk. This is called once all 8
  /// neighbors have been decorated, so nothing else will write to this chunk
  /// after this point. It must only edit `chunk`.
  fn ice(&self, ctx: &Context, chunk: &mut Chunk, pos: ChunkPos);
}

pub struct PartialWorld<'a> {
  info:    &'a BlockInfoSupplier,
  storage: Box<dyn PartialWorldStorage + 'a>,

  undo_stack: Vec<UndoFrame>,
}

#[derive(Default)]
struct UndoFrame {
  blocks: Vec<(Pos, StateId)>,
}

pub trait PartialWorldStorage {
  fn get(&self, pos: Pos) -> StateId;
  fn set(&mut self, pos: Pos, block: StateId);
  fn surfaces(&self, pos: Pos) -> &[u8];
  /// See `Chunk::cache`. `None` if the storage doesn't keep any.
  fn chunk_cache(&self, _pos: ChunkPos) -> Option<&ChunkCache> { None }
}

impl<'a> PartialWorld<'a> {
  pub fn new(info: &'a BlockInfoSupplier, storage: impl PartialWorldStorage + 'a) -> Self {
    PartialWorld { info, storage: Box::new(storage), undo_stack: vec![] }
  }
}

pub struct StagedWorldStorage {
  /// A chunk existing in here means its either decorated or about to be
  /// decorated.
  ///
  /// This struct doesn't have any interior mutability, so a chunk existing in
  /// here means its decorated (but its neighbors aren't necessarily).
  chunks: HashMap<ChunkPos, StagedChunk>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
  Base,
  Decorated,
  NeighborDecorated,
}

struct StagedChunk {
  /// No stage means the chunk is empty.
  stage: Stage,
  chunk: Chunk,
}

/// The maximum radius of a single decoration, in chunks.
const RADIUS: i32 = 1;

impl StagedWorldStorage {
  #[allow(clippy::new_without_default)]
  pub fn new() -> Self { StagedWorldStorage { chunks: HashMap::new() } }
}

impl fmt::Display for StagedWorldStorage {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "PartialWorld {{")?;

    let min_x = self.chunks.keys().map(|p| p.x).min().unwrap_or(0);
    let max_x = self.chunks.keys().map(|p| p.x).max().unwrap_or(0);
    let min_z = self.chunks.keys().map(|p| p.z).min().unwrap_or(0);
    let max_z = self.chunks.keys().map(|p| p.z).max().unwrap_or(0);

    for z in min_z..=max_z {
      write!(f, "\n  ")?;
      for x in min_x..=max_x {
        let pos = ChunkPos::new(x, z);
        let stage = match self.chunks.get(&pos).map(|c| c.stage) {
          Some(Stage::Base) => "B",
          Some(Stage::Decorated) => "D",
          Some(Stage::NeighborDecorated) => "N",
          None => " ",
        };
        write!(f, "{} ", stage)?;
      }
    }
    write!(f, "\n}}")
  }
}
