use super::model::Position;
use super::queue::QueueEntry;
use std::collections::{BinaryHeap, HashMap};

fn letter_to_index(c: char) -> Option<usize> {
    let c = c.to_ascii_lowercase();
    if c.is_ascii_lowercase() {
        Some((c as u8 - b'a') as usize)
    } else {
        None
    }
}

#[derive(Debug)]
pub struct Map {
    start: Position,
    end: Position,
    tiles: HashMap<Position, usize>,
}

impl Map {
    pub fn from_string(input: &str) -> Self {
        let mut tiles = HashMap::new();
        let mut start: Option<Position> = None;
        let mut end: Option<Position> = None;

        input.lines().enumerate().for_each(|(y, line)| {
            line.chars().enumerate().for_each(|(x, character)| {
                let elevation = match character {
                    'S' => {
                        start = Some((x, y));
                        0
                    }
                    'E' => {
                        end = Some((x, y));
                        letter_to_index('z').unwrap()
                    }
                    _ => letter_to_index(character).unwrap(),
                };

                tiles.insert((x, y), elevation);
            })
        });

        Self {
            tiles,
            start: start.unwrap(),
            end: end.unwrap(),
        }
    }
}

fn adjacent_positions(position: &Position) -> Vec<Position> {
    let (x, y) = *position;

    let mut result = vec![(x + 1, y), (x, y + 1)];

    if x > 0 {
        result.push((x - 1, y));
    }

    if y > 0 {
        result.push((x, y - 1));
    }

    result
}

impl Map {
    fn can_move(&self, from: &Position, to: &Position) -> bool {
        let from_elevation = self.tiles.get(from);
        let to_elevation = self.tiles.get(to);

        if from_elevation.is_none() || to_elevation.is_none() {
            return false;
        }

        let to_elevation = to_elevation.unwrap();
        let from_elevation = from_elevation.unwrap();

        from_elevation > to_elevation || to_elevation - from_elevation <= 1
    }

    pub fn least_steps(&self) -> Option<usize> {
        let Map { start, end, .. } = self;

        let entry = QueueEntry::new(*start, 0);
        let mut queue = BinaryHeap::from([entry]);

        let mut steps: HashMap<Position, usize> = HashMap::from([(*start, 0)]);
        let mut came_from: HashMap<Position, Position> = HashMap::new();

        while let Some(entry) = queue.pop() {
            let current = entry.position;

            for next in adjacent_positions(&current) {
                if !self.can_move(&current, &next) {
                    continue;
                }

                let current_best = steps.get(&next).unwrap_or(&usize::MAX);
                let previous_score = steps.get(&current).unwrap_or(&usize::MAX);

                let new_score = previous_score + 1;

                if &new_score >= current_best {
                    continue;
                }

                steps.insert(next, new_score);
                came_from.insert(next, current);

                if &next == end {
                    return Some(new_score);
                }

                let entry = QueueEntry::new(next, new_score);
                queue.push(entry);
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_least_steps() {
        let input = "Sabqponm\nabcryxxl\naccszExk\nacctuvwj\nabdefghi";

        let map = Map::from_string(input);
        assert_eq!(map.least_steps(), Some(31));
    }
}
