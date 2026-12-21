mod day_01;
mod day_02;
mod day_03;
mod day_04;
mod day_05;
mod day_06;
mod day_07;
mod day_08;
mod day_09;
mod day_10;
mod day_11;
mod day_12;
mod model;
mod util;

use std::{fmt::Display, io::stdin, time::Instant};

fn execute_day<T1: Display, T2: Display>(part1: impl FnOnce() -> T1, part2: impl FnOnce() -> T2) {
    let start = Instant::now();
    println!("part 1: {} ({}µs)", part1(), start.elapsed().as_micros());
    let start = Instant::now();
    println!("part 2: {} ({}µs)", part2(), start.elapsed().as_micros());
}

fn main() {
    println!("solve for day: ");
    let mut buffer = String::new();
    stdin().read_line(&mut buffer).unwrap();

    let day = buffer.trim().parse().expect("type a valid number");

    println!("day {day}");

    match day {
        1 => execute_day(day_01::solve_part_1, day_01::solve_part_2),
        2 => execute_day(day_02::solve_part_1, day_02::solve_part_2),
        3 => execute_day(day_03::solve_part_1, day_03::solve_part_2),
        4 => execute_day(day_04::solve_part_1, day_04::solve_part_2),
        5 => execute_day(day_05::solve_part_1, day_05::solve_part_2),
        6 => execute_day(day_06::solve_part_1, day_06::solve_part_2),
        7 => execute_day(day_07::solve_part_1, day_07::solve_part_2),
        8 => execute_day(day_08::solve_part_1, day_08::solve_part_2),
        9 => execute_day(day_09::solve_part_1, day_09::solve_part_2),
        10 => execute_day(day_10::solve_part_1, day_10::solve_part_2),
        11 => execute_day(day_11::solve_part_1, day_11::solve_part_2),
        12 => execute_day(day_12::solve_part_1, day_12::solve_part_2),
        _ => {
            println!("not yet solved");
        }
    }
}
