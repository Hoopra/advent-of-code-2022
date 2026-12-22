mod monkey;

use std::collections::HashMap;

use crate::{day_11::monkey::Monkey, util::read_input};

fn monkey_state_after_rounds(input: &str, rounds: u32) -> HashMap<usize, Monkey> {
    let mut monkeys: HashMap<usize, Monkey> = input
        .split("\n\n")
        .enumerate()
        .map(|(index, text)| (index, Monkey::from_text(text)))
        .collect();

    let mut passed = vec![];

    for _ in 0..rounds {
        for i in 0..monkeys.len() {
            let monkey = monkeys.get_mut(&i).unwrap();
            passed.append(&mut monkey.inspect_items());

            while let Some((i, passed_item)) = passed.pop() {
                let monkey = monkeys.get_mut(&i).unwrap();
                monkey.add_item(passed_item);
            }
        }
    }

    monkeys
}

fn multiply_busiest_monkeys(monkeys: HashMap<usize, Monkey>) -> u32 {
    let mut monkeys: Vec<&Monkey> = monkeys.values().collect();
    monkeys.sort();

    monkeys
        .iter()
        .take(2)
        .fold(1, |result, monkey| result * monkey.total_inspections)
}

pub fn solve_part_1() -> u32 {
    let input = read_input("src/day_11/input.txt");

    let monkeys = monkey_state_after_rounds(&input, 20);
    multiply_busiest_monkeys(monkeys)
}

pub fn solve_part_2() -> i32 {
    let _input = read_input("src/day_11/input.txt");

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulates_monkey_rounds_from_input() {
        let input = "Monkey 0:\nStarting items: 79, 98\nOperation: new = old * 19\nTest: divisible by 23\nIf true: throw to monkey 2\nIf false: throw to monkey 3\n\nMonkey 1:\nStarting items: 54, 65, 75, 74\nOperation: new = old + 6\nTest: divisible by 19\nIf true: throw to monkey 2\nIf false: throw to monkey 0\n\nMonkey 2:\nStarting items: 79, 60, 97\nOperation: new = old * old\nTest: divisible by 13\nIf true: throw to monkey 1\nIf false: throw to monkey 3\n\nMonkey 3:\nStarting items: 74\nOperation: new = old + 3\nTest: divisible by 17\nIf true: throw to monkey 0\nIf false: throw to monkey 1";

        let monkeys = monkey_state_after_rounds(input, 1);

        let monkey = monkeys.get(&0).unwrap();
        assert_eq!(monkey.held_items(), &vec![20, 23, 27, 26]);

        let monkey = monkeys.get(&1).unwrap();
        assert_eq!(monkey.held_items(), &vec![2080, 25, 167, 207, 401, 1046]);

        let monkey = monkeys.get(&2).unwrap();
        assert_eq!(monkey.held_items().len(), 0);

        let monkey = monkeys.get(&3).unwrap();
        assert_eq!(monkey.held_items().len(), 0);
    }

    #[test]
    fn simulates_20_monkey_rounds_from_input() {
        let input = "Monkey 0:\nStarting items: 79, 98\nOperation: new = old * 19\nTest: divisible by 23\nIf true: throw to monkey 2\nIf false: throw to monkey 3\n\nMonkey 1:\nStarting items: 54, 65, 75, 74\nOperation: new = old + 6\nTest: divisible by 19\nIf true: throw to monkey 2\nIf false: throw to monkey 0\n\nMonkey 2:\nStarting items: 79, 60, 97\nOperation: new = old * old\nTest: divisible by 13\nIf true: throw to monkey 1\nIf false: throw to monkey 3\n\nMonkey 3:\nStarting items: 74\nOperation: new = old + 3\nTest: divisible by 17\nIf true: throw to monkey 0\nIf false: throw to monkey 1";

        let monkeys = monkey_state_after_rounds(input, 20);

        let monkey = monkeys.get(&0).unwrap();
        assert_eq!(monkey.held_items(), &vec![10, 12, 14, 26, 34]);

        let monkey = monkeys.get(&1).unwrap();
        assert_eq!(monkey.held_items(), &vec![245, 93, 53, 199, 115]);

        let monkey = monkeys.get(&2).unwrap();
        assert_eq!(monkey.held_items().len(), 0);

        let monkey = monkeys.get(&3).unwrap();
        assert_eq!(monkey.held_items().len(), 0);

        let monkeys = monkey_state_after_rounds(input, 20);
        assert_eq!(multiply_busiest_monkeys(monkeys), 10605);
    }
}
