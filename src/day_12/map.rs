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

type StepsMap = HashMap<Position, usize>;

fn dijkstra(
    start: &Position,
    end: &Position,
    find_adjacent: impl Fn(&Position) -> Vec<Position>,
    steps: Option<&mut StepsMap>,
) -> Option<usize> {
    let entry = QueueEntry::new(*start, 0);
    let mut queue = BinaryHeap::from([entry]);

    let steps = match steps {
        Some(steps) => steps,
        None => &mut HashMap::new(),
    };

    steps.insert(*start, 0);

    let mut came_from: HashMap<Position, Position> = HashMap::new();

    while let Some(entry) = queue.pop() {
        let current = entry.position;

        for next in find_adjacent(&current) {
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

    fn adjacent_positions(&self, position: &Position) -> Vec<Position> {
        let (x, y) = *position;

        let mut result = vec![(x + 1, y), (x, y + 1)];

        if x > 0 {
            result.push((x - 1, y));
        }

        if y > 0 {
            result.push((x, y - 1));
        }

        result
            .into_iter()
            .filter(|other| self.can_move(position, other))
            .collect()
    }

    pub fn least_steps_to_end(&self, steps: Option<&mut StepsMap>) -> Option<usize> {
        let Map { start, end, .. } = self;

        dijkstra(
            start,
            end,
            |position| self.adjacent_positions(position),
            steps,
        )
    }

    pub fn least_steps_to_lowest_elevation(&self) -> Option<usize> {
        let mut cache: StepsMap = HashMap::new();

        let result = self.least_steps_to_end(Some(&mut cache));

        if result.is_none() {
            return None;
        }

        cache
            .into_iter()
            .filter_map(|(position, _)| {
                let elevation = self.tiles.get(&position).unwrap();

                if elevation != &0 {
                    return None;
                }

                dijkstra(
                    &position,
                    &self.end,
                    |position| self.adjacent_positions(position),
                    None,
                )
            })
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_least_steps_start_to_end() {
        let input = "Sabqponm\nabcryxxl\naccszExk\nacctuvwj\nabdefghi";

        let map = Map::from_string(input);
        assert_eq!(map.least_steps_to_end(None).unwrap(), 31);
    }

    #[test]
    fn finds_least_steps_end_to_lowest() {
        let input = "Sabqponm\nabcryxxl\naccszExk\nacctuvwj\nabdefghi";

        let map = Map::from_string(input);
        assert_eq!(map.least_steps_to_lowest_elevation(), Some(29));
    }
}
