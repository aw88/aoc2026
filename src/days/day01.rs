use std::collections::HashMap;

pub fn part1(input: &str) -> usize {
    let mut frequencies = count_frequencies(input).into_iter().collect::<Vec<_>>();
    frequencies.sort_by_key(|(_, v)| *v);

    let most_frequent = frequencies.last_chunk::<3>().unwrap();

    let result = most_frequent.iter().map(|(n, _)| n).product();

    result
}

pub fn part2(input: &str) -> usize {
    let mut frequencies = count_frequencies(input).into_iter().collect::<Vec<_>>();
    frequencies.sort_by_key(|(_, v)| *v);

    let least_frequent = frequencies.first_chunk::<3>().unwrap();

    let result = least_frequent.iter().map(|(n, _)| n).product();

    result
}

fn count_frequencies(input: &str) -> HashMap<usize, usize> {
    input.lines().map(|l| l.parse::<usize>().unwrap()).fold(
        HashMap::<usize, usize>::new(),
        |mut m, x| {
            *m.entry(x).or_default() += 1;
            m
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_frequences() {
        let input = "1\n1\n1\n2\n3\n4\n4\n5";
        let result = count_frequencies(&input);

        let expected = HashMap::<usize, usize>::from([(1, 3), (2, 1), (3, 1), (4, 2), (5, 1)]);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_part1_result() {
        let input = std::fs::read_to_string("input/day01.test.txt").unwrap();
        let result = part1(&input);

        assert_eq!(result, 186276);
    }

    #[test]
    fn test_part2_result() {
        let input = std::fs::read_to_string("input/day01.test.txt").unwrap();
        let result = part2(&input);

        assert_eq!(result, 193050);
    }
}
