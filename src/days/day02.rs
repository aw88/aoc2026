#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl From<Color> for usize {
    fn from(value: Color) -> Self {
        match value {
            Color::R => 1,
            Color::O => 2,
            Color::Y => 3,
            Color::G => 4,
            Color::B => 5,
            Color::V => 6,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParseColorError;

impl TryFrom<char> for Color {
    type Error = ParseColorError;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::R),
            'o' => Ok(Color::O),
            'y' => Ok(Color::Y),
            'g' => Ok(Color::G),
            'b' => Ok(Color::B),
            'v' => Ok(Color::V),
            _ => Err(ParseColorError),
        }
    }
}

fn step_distance(from: Color, to: Color) -> usize {
    let from_n = usize::from(from);
    let to_n = usize::from(to);

    if to_n <= from_n {
        6 + to_n - from_n
    } else {
        to_n - from_n
    }
}

fn sort_by_order(colors: &mut [Color], order: &[Color]) {
    colors.sort_by_key(|c| {
        order
            .iter()
            .position(|item| item == c)
            .unwrap_or(usize::MAX)
    });
}

pub fn part1(input: &str) -> usize {
    let route = input.chars().filter_map(|c| Color::try_from(c).ok());

    route
        .fold((0, Color::R), |acc, n| {
            let distance = acc.0 + step_distance(acc.1, n);
            (distance, n)
        })
        .0
}

pub fn part2(input: &str) -> usize {
    let order = vec![Color::R, Color::V, Color::B, Color::G, Color::Y, Color::O];

    let mut route = input
        .chars()
        .filter_map(|c| Color::try_from(c).ok())
        .collect::<Vec<_>>();

    sort_by_order(&mut route, &order);

    route
        .iter()
        .fold((0, Color::R), |acc, n| {
            let distance = acc.0 + step_distance(acc.1, *n);
            (distance, *n)
        })
        .0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_color() {
        let input = 'r';
        let result = Color::try_from(input);
        assert_eq!(result, Ok(Color::R));
    }

    #[test]
    fn test_distance() {
        let result = step_distance(Color::R, Color::O);
        assert_eq!(result, 1);

        let result = step_distance(Color::O, Color::B);
        assert_eq!(result, 3);

        let result = step_distance(Color::B, Color::B);
        assert_eq!(result, 6);

        let result = step_distance(Color::B, Color::V);
        assert_eq!(result, 1);

        let result = step_distance(Color::V, Color::B);
        assert_eq!(result, 5);
    }

    #[test]
    fn test_part1_result() {
        let input = "roygbv";
        let result = part1(&input);
        assert_eq!(result, 11);

        let input = "vbgyor";
        let result = part1(&input);
        assert_eq!(result, 30);

        let input = "vvvvvv";
        let result = part1(&input);
        assert_eq!(result, 35);
    }

    #[test]
    fn test_part2_result() {
        let input = "rybryb";
        let result = part2(&input);
        assert_eq!(result, 32);

        let input = "vrvbvg";
        let result = part2(&input);
        assert_eq!(result, 33);

        let input = "groovyyoyo";
        let result = part2(&input);
        assert_eq!(result, 55);

        let input = "roygbvroygbvroygbv";
        let result = part2(&input);
        assert_eq!(result, 103);
    }
}
