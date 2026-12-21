mod map;
mod model;
mod queue;

use crate::util::read_input;
use map::Map;

pub fn solve_part_1() -> usize {
    let input = read_input("src/day_12/input.txt");

    let map = Map::from_string(&input);
    map.least_steps().unwrap()
}

pub fn solve_part_2() -> i32 {
    let _input = read_input("src/day_12/input.txt");

    0
}
