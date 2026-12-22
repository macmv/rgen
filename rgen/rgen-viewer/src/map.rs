//! Which part of the world is on screen, and the overlays drawn over the tiles.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke, Vec2};
use rgen_base::{ChunkPos, Pos};

use crate::{
  contours::{self, Style},
  region::{REGION_SIZE, RegionPos},
  render::{RenderMode, TOPO_BORDER},
  tiles::{Area, Tiles},
};

/// The limits of the wheel, in physical pixels per block.
const MIN_ZOOM: f64 = 0.125;
const MAX_ZOOM: f64 = 32.0;

#[derive(Clone, Copy)]
pub struct MapView {
  /// Points per block.
  zoom:   f64,
  /// The block position of the top left corner of the map.
  origin: (f64, f64),
}

impl MapView {
  pub fn new() -> MapView { MapView { zoom: 0.5, origin: (0.0, 0.0) } }

  /// Points per block.
  pub fn zoom(&self) -> f64 { self.zoom }

  /// Moves the map along with the mouse.
  pub fn drag(&mut self, delta: Vec2) {
    self.origin.0 -= f64::from(delta.x) / self.zoom;
    self.origin.1 -= f64::from(delta.y) / self.zoom;
  }

  /// Zooms by one power of two per notch of the wheel, keeping the block at
  /// `offset` from the corner of the map where it is.
  pub fn zoom_around(&mut self, offset: Vec2, notches: f64, pixels_per_point: f32) {
    let block = self.block_at(offset);
    let ppp = f64::from(pixels_per_point);
    // A change of scale can leave the zoom past a limit, so don't jump back.
    let (min, max) = ((MIN_ZOOM / ppp).min(self.zoom), (MAX_ZOOM / ppp).max(self.zoom));
    self.zoom = (self.zoom * 2.0_f64.powf(notches)).clamp(min, max);
    self.origin =
      (block.0 - f64::from(offset.x) / self.zoom, block.1 - f64::from(offset.y) / self.zoom);
  }

  /// The fractional block position at `offset` from the corner of the map.
  pub fn block_at(&self, offset: Vec2) -> (f64, f64) {
    (
      self.origin.0 + f64::from(offset.x) / self.zoom,
      self.origin.1 + f64::from(offset.y) / self.zoom,
    )
  }

  /// Where a fractional block position is on screen.
  pub fn screen(&self, rect: Rect, block: (f64, f64)) -> Pos2 {
    rect.min
      + Vec2::new(
        ((block.0 - self.origin.0) * self.zoom) as f32,
        ((block.1 - self.origin.1) * self.zoom) as f32,
      )
  }

  fn screen_pos(&self, rect: Rect, pos: Pos) -> Pos2 {
    self.screen(rect, (f64::from(pos.x), f64::from(pos.z)))
  }

  /// The blocks at the top left and bottom right corners of the map.
  pub fn corners(&self, rect: Rect) -> ((f64, f64), (f64, f64)) {
    (self.origin, self.block_at(rect.size()))
  }

  /// The regions to render, with one extra on each side to make panning
  /// smoother.
  pub fn area(&self, rect: Rect, pixels_per_point: f32) -> Area {
    let level = RegionPos::level_for(1.0 / (self.zoom * f64::from(pixels_per_point)));
    let (min, max) = self.corners(rect);
    let region = |block: (f64, f64)| {
      RegionPos::from_pos(Pos::new(block.0.floor() as i32, 0, block.1.floor() as i32), level)
    };
    let (min, max) = (region(min), region(max));
    Area { level, min: (min.x - 1, min.z - 1), max: (max.x + 1, max.z + 1) }
  }

  pub fn draw_tiles(&self, painter: &Painter, rect: Rect, tiles: &Tiles, mode: RenderMode) {
    let area = self.area(rect, painter.ctx().pixels_per_point());
    // The border of a topographic tile is only there to smooth its edges.
    let border = if mode == RenderMode::Topo { TOPO_BORDER } else { 0 };
    let inset = border as f32 / (REGION_SIZE + border * 2) as f32;
    let uv = Rect::from_min_max(Pos2::new(inset, inset), Pos2::new(1.0 - inset, 1.0 - inset));
    let tile = |region: RegionPos| {
      let min = region.min_block_pos();
      let max = min + Pos::new(region.span(), 0, region.span());
      Rect::from_min_max(self.screen_pos(rect, min), self.screen_pos(rect, max))
    };

    // Until every tile is ready, show those of other levels underneath, with
    // the closest level on top.
    if area.regions().any(|region| tiles.get(mode, region).is_none()) {
      let mut others: Vec<_> = tiles
        .cached(mode)
        .filter(|&(region, _)| region.level != area.level && tile(region).intersects(rect))
        .collect();
      others.sort_by_key(|(region, _)| std::cmp::Reverse(region.level.abs_diff(area.level)));
      for (region, texture) in others {
        painter.image(texture.id(), tile(region), uv, Color32::WHITE);
      }
    }

    for region in area.regions() {
      if let Some(texture) = tiles.get(mode, region) {
        painter.image(texture.id(), tile(region), uv, Color32::WHITE);
      }
    }
  }

  /// The contour lines of the tiles, which go over all of their images.
  pub fn draw_contours(
    &self,
    painter: &Painter,
    rect: Rect,
    tiles: &Tiles,
    mode: RenderMode,
    interval: i32,
    style: Style,
  ) {
    let area = self.area(rect, painter.ctx().pixels_per_point());
    let visible = area.regions().filter(|region| {
      let min = region.min_block_pos();
      // Lines reach up to a sample past the east and south edges.
      let size = region.span() + region.stride();
      let max = min + Pos::new(size, 0, size);
      Rect::from_min_max(self.screen_pos(rect, min), self.screen_pos(rect, max)).intersects(rect)
    });
    let visible: Vec<_> = visible.collect();
    let lines = visible.iter().flat_map(|&region| tiles.contours(mode, region));
    contours::draw(painter, rect, self, lines, interval, style);
  }

  /// Highlights exactly the physical pixels that the block's texel colors, or a
  /// single pixel if the block is smaller than that.
  pub fn draw_block_outline(&self, painter: &Painter, rect: Rect, pos: Pos) {
    let scale = painter.ctx().pixels_per_point();
    let min = self.screen_pos(rect, pos);
    let max = self.screen_pos(rect, pos + Pos::new(1, 0, 1));
    let pixels = |min: f32, max: f32| {
      let (start, end) = ((min * scale).round(), (max * scale).round());
      if end > start {
        (start, end)
      } else {
        let center = ((min + max) / 2.0 * scale).floor();
        (center, center + 1.0)
      }
    };
    let ((left, right), (top, bottom)) = (pixels(min.x, max.x), pixels(min.y, max.y));

    // Plain quads, as strokes spill outside of their rect, and filled rects get
    // blurred edges.
    let mut mesh = egui::Mesh::default();
    let mut fill = |left: f32, top: f32, right: f32, bottom: f32| {
      let min = Pos2::new(left / scale, top / scale);
      let max = Pos2::new(right / scale, bottom / scale);
      mesh.add_colored_rect(Rect::from_min_max(min, max), Color32::BLUE);
    };
    // An outline one point wide inside the block, or all of a small block.
    let width = scale.round().max(1.0);
    if right - left <= 2.0 * width || bottom - top <= 2.0 * width {
      fill(left, top, right, bottom);
    } else {
      fill(left, top, right, top + width);
      fill(left, bottom - width, right, bottom);
      fill(left, top + width, left + width, bottom - width);
      fill(right - width, top + width, right, bottom - width);
    }
    painter.add(mesh);
  }

  /// An arrow to a dot, from one drainage sample to the next one downstream.
  pub fn draw_arrow(&self, painter: &Painter, rect: Rect, from: Pos, to: Pos) {
    let (from, to) = (self.screen_pos(rect, from), self.screen_pos(rect, to));
    painter.line_segment([from, to], Stroke::new(2.0_f32, Color32::WHITE));
    painter.rect_filled(Rect::from_center_size(to, Vec2::splat(6.0)), 0.0, Color32::WHITE);
  }

  pub fn draw_chunk_borders(&self, painter: &Painter, rect: Rect) {
    let (min, max) = self.corners(rect);
    let chunk =
      |block: (f64, f64)| Pos::new(block.0.floor() as i32, 0, block.1.floor() as i32).chunk();
    let (min, max) = (chunk(min), chunk(max));
    let stroke = egui::Stroke::new(1.0_f32, Color32::YELLOW);
    for x in min.x..=max.x + 1 {
      let x = self.screen_pos(rect, ChunkPos::new(x, 0).min_block_pos()).x;
      painter.vline(x, rect.y_range(), stroke);
    }
    for z in min.z..=max.z + 1 {
      let y = self.screen_pos(rect, ChunkPos::new(0, z).min_block_pos()).y;
      painter.hline(rect.x_range(), y, stroke);
    }
  }
}
