#[derive(Debug, PartialEq, Eq)]
struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

impl<T> Grid<T> {
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    fn lookup(&self, x: usize, y: usize) -> Option<&T> {
        if x < self.width && y < self.height {
            Some(&self.data[self.idx(x, y)])
        } else {
            None
        }
    }
}

fn parse_input(input: &str) -> Grid<bool> {
    let mut lines = input.lines();
    let width = lines.next().unwrap().len();
    let mut height = 0;

    let mut data: Vec<bool> = vec![];

    for line in input.lines() {
        height += 1;
        for c in line.chars() {
            match c {
                '.' => data.push(false),
                '#' => data.push(true),
                _ => (),
            }
        }
    }

    Grid {
        width,
        height,
        data,
    }
}

pub fn part1(input: &str) -> usize {
    let grid = parse_input(input);
    let mut squares = 0;

    for y0 in 0..grid.height {
        for x0 in 0..grid.width {
            // Top left corner of a potential square
            if *grid.lookup(x0, y0).unwrap() {
                // Find at any more points on the row (top-right)
                for x1 in (x0 + 1)..grid.height {
                    if *grid.lookup(x1, y0).unwrap_or(&false) {
                        let side = x1 - x0;
                        let y1 = y0 + side;

                        // Check corresponding bottom points
                        let p01 = grid.lookup(x0, y1);
                        let p11 = grid.lookup(x1, y1);

                        if p01 == Some(&true) && p11 == Some(&true) {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares
}

pub fn part2(_input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let input = "...\n##.\n##.";
        let result = parse_input(input);
        let expected = Grid {
            width: 3,
            height: 3,
            data: vec![false, false, false, true, true, false, true, true, false],
        };
        assert_eq!(result, expected);

        let input = "#..#\n.##.\n.##.\n#..#";
        let result = parse_input(input);
        let expected = Grid {
            width: 4,
            height: 4,
            data: vec![
                true, false, false, true, false, true, true, false, false, true, true, false, true,
                false, false, true,
            ],
        };
        assert_eq!(result, expected);

        let input = std::fs::read_to_string("input/day03.test.txt").unwrap();
        let result = parse_input(&input);
        let expected = Grid {
            width: 5,
            height: 5,
            data: vec![
                true, false, true, false, true, false, false, false, false, false, true, false,
                true, false, true, false, false, false, false, false, true, false, true, false,
                true,
            ],
        };
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part1_result() {
        let input = "...\n##.\n##.";
        let result = part1(&input);
        assert_eq!(result, 1);

        let input = "#..#\n.##.\n.##.\n#..#";
        let result = part1(&input);
        assert_eq!(result, 2);

        let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        let result = part1(&input);
        assert_eq!(result, 5);

        let input = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#";
        let result = part1(&input);
        assert_eq!(result, 2);

        let input = "#####\n#####\n#####\n#####\n#####";
        let result = part1(&input);
        assert_eq!(result, 30);

        let input = std::fs::read_to_string("input/day03.test.txt").unwrap();
        let result = part1(&input);
        assert_eq!(result, 5);
    }
}
