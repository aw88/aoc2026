mod days;

fn main() {
    let input = std::fs::read_to_string("input/day01.txt").unwrap();
    println!("Day 01: Part 1: {}", days::day01::part1(&input));
    println!("Day 01: Part 2: {}", days::day01::part2(&input));

    let input = std::fs::read_to_string("input/day02.txt").unwrap();
    println!("Day 02: Part 1: {}", days::day02::part1(&input));
    println!("Day 02: Part 2: {}", days::day02::part2(&input));

    let input = std::fs::read_to_string("input/day03.txt").unwrap();
    println!("Day 03: Part 1: {}", days::day03::part1(&input));
    println!("Day 03: Part 2: {}", days::day03::part2(&input));

    let input = std::fs::read_to_string("input/day05.txt").unwrap();
    println!("Day 05: Part 1: {}", days::day05::part1(&input));
}
