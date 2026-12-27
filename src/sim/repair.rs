//! Safety net that rebuilds blobs whose outline broke or that got swallowed by another.

use super::blob::{level_area, Blob, BlobState};
use super::geometry;
use super::vec2::{vec2, Vec2};
use super::Sim;

/// Rebuilt blobs start at this fraction of their size and inflate in place.
const REBUILD_SCALE: f32 = 0.35;
const EDGE_MARGIN: f32 = 30.0;

impl Sim {
    /// Returns how many blobs had to be rebuilt. Normally zero.
    pub(super) fn repair_blobs(&mut self) -> u32 {
        let mut repaired = 0;
        for i in 0..self.blobs.len() {
            let blob = &self.blobs[i];
            let broken = self.is_broken(blob);
            if !broken && !self.is_swallowed(blob) {
                continue;
            }
            let state = if broken { BlobState::Free } else { blob.state };
            let center = self.safe_position(blob.center());
            let area = level_area(blob.level) * REBUILD_SCALE;
            let mut rebuilt = Blob::circle(blob.id, blob.level, state, center, area);
            rebuilt.start_area = area;
            rebuilt.since_merge = 0.0;
            rebuilt.counted = blob.counted;
            rebuilt.grounded = true;
            self.blobs[i] = rebuilt;
            repaired += 1;
        }
        repaired
    }

    fn is_broken(&self, blob: &Blob) -> bool {
        let center = blob.center();
        let area = geometry::area(&blob.points);
        let outside = !(0.0..=self.width).contains(&center.x) || !(0.0..=self.height).contains(&center.y);
        // NaN fails every comparison, so ask whether the area is good instead of bad.
        let area_ok = area >= 0.25 * blob.target_area();
        !center.is_finite() || !area_ok || (outside && !blob.is_entering())
    }

    fn is_swallowed(&self, blob: &Blob) -> bool {
        self.blobs.iter().any(|other| {
            other.level > blob.level
                && other.bounds.encloses(&blob.bounds)
                && blob.points.iter().all(|&p| geometry::contains(&other.points, p))
        })
    }

    fn safe_position(&self, wanted: Vec2) -> Vec2 {
        if !wanted.is_finite() {
            return vec2(self.width * 0.5, self.height * 0.5);
        }
        vec2(
            wanted.x.clamp(EDGE_MARGIN, self.width - EDGE_MARGIN),
            wanted.y.clamp(EDGE_MARGIN, self.height - EDGE_MARGIN),
        )
    }
}
