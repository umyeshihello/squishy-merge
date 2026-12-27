//! Merging twins: two touching blobs with the same number become the next one.

use super::blob::{level_area, point_count, Blob, BlobState};
use super::config::*;
use super::geometry;
use super::vec2::Vec2;
use super::{Event, Merge, Sim};

impl Sim {
    /// Merge the twins that touched during this tick.
    pub(super) fn merge_twins(&mut self) {
        for (a, b) in std::mem::take(&mut self.twins) {
            // Contacts repeat over the substeps, so either blob may already be gone.
            let (Some(i), Some(j)) = (self.index_of(a), self.index_of(b)) else {
                continue;
            };
            if can_merge(&self.blobs[i]) && can_merge(&self.blobs[j]) {
                // Remove the later one first so the earlier index stays valid.
                let second = self.blobs.remove(i.max(j));
                let first = self.blobs.remove(i.min(j));
                self.merge(&first, &second);
            }
        }
    }

    fn index_of(&self, id: u32) -> Option<usize> {
        self.blobs.iter().position(|blob| blob.id == id)
    }

    fn merge(&mut self, a: &Blob, b: &Blob) {
        let id = self.take_id();
        let blob = fuse(id, a, b);
        self.merges_into[blob.level as usize] += 1;
        self.events.push(Event::Merge(Merge {
            level: blob.level,
            chain: blob.chain,
            on_bar: blob.state == BlobState::Bar,
            in_air: blob.state == BlobState::Free && !blob.grounded,
            position: blob.center(),
        }));
        self.blobs.push(blob);
    }
}

pub(super) fn can_merge(blob: &Blob) -> bool {
    blob.since_merge > MERGE_COOLDOWN && !blob.is_entering() && blob.level < MAX_LEVEL
}

/// Zip two outlines together where they are closest. The result starts out shaped like
/// a peanut and rounds itself out.
fn fuse(id: u32, a: &Blob, b: &Blob) -> Blob {
    let level = a.level + 1;
    let (at_a, at_b) = geometry::closest_points(&a.points, &b.points);
    let points = [opened_at(&a.points, at_a), opened_at(&b.points, at_b)].concat();
    let velocities = [opened_at(&a.velocities, at_a), opened_at(&b.velocities, at_b)].concat();
    let (points, velocities) = geometry::resample(&points, &velocities, point_count(level));

    let both_on_bar = a.state == BlobState::Bar && b.state == BlobState::Bar;
    let state = if both_on_bar { BlobState::Bar } else { BlobState::Free };
    let start_area = geometry::area(&points);
    let mut blob = Blob::new(id, level, state, points, velocities);
    // Continue the motion of the two blobs, so drawing between ticks shows no jump.
    for (last, &velocity) in blob.last_points.iter_mut().zip(&blob.velocities) {
        *last -= velocity * TICK;
    }
    blob.start_area = start_area.clamp(level_area(level) * 0.4, level_area(level) * 1.7);
    blob.since_merge = 0.0;
    blob.counted = true;
    blob.grounded = a.grounded || b.grounded;
    blob.chain = running_chain(a).max(running_chain(b)) + 1;
    blob
}

/// The ring as an open list that starts after `index` and leaves that entry out.
fn opened_at(ring: &[Vec2], index: usize) -> Vec<Vec2> {
    [&ring[index + 1..], &ring[..index]].concat()
}

fn running_chain(blob: &Blob) -> u32 {
    if blob.since_merge < CHAIN_WINDOW {
        blob.chain
    } else {
        0
    }
}
