use super::model::Position;
use std::cmp::Ordering;

#[derive(Debug, PartialEq, Eq)]
pub struct QueueEntry {
    pub distance: usize,
    pub position: Position,
}

impl QueueEntry {
    pub fn new(position: Position, distance: usize) -> Self {
        Self { distance, position }
    }
}

impl QueueEntry {
    fn score(&self) -> usize {
        self.distance
    }
}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other.score().cmp(&self.score())
    }
}
