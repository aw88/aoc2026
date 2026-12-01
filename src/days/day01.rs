use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

trait Frequencies<K, V> {
    fn least_frequent<const N: usize>(&self) -> Vec<K>;
    fn most_frequent<const N: usize>(&self) -> Vec<K>;
}

impl Frequencies<usize, usize> for HashMap<usize, usize> {
    fn least_frequent<const N: usize>(&self) -> Vec<usize> {
        let mut heap = BinaryHeap::with_capacity(N + 1);

        for (&n, &count) in self {
            heap.push((count, n));
            if heap.len() > N {
                heap.pop();
            }
        }

        heap.into_iter().map(|(_, n)| n).collect()
    }

    fn most_frequent<const N: usize>(&self) -> Vec<usize> {
        let mut heap = BinaryHeap::with_capacity(N + 1);

        for (&n, &count) in self {
            heap.push(Reverse((count, n)));
            if heap.len() > N {
                heap.pop();
            }
        }

        heap.into_iter().map(|Reverse((_, n))| n).collect()
    }
}

pub fn part1(input: &str) -> usize {
    let frequencies = count_frequencies(input);
    let most_frequent = frequencies.most_frequent::<3>();

    let result = most_frequent.iter().product();

    result
}

pub fn part2(input: &str) -> usize {
    let frequencies = count_frequencies(input);
    let least_frequent = frequencies.least_frequent::<3>();

    let result = least_frequent.iter().product();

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

        let expected = HashMap::from([(1, 3), (2, 1), (3, 1), (4, 2), (5, 1)]);

        assert_eq!(result, expected);
    }

    #[test]
    fn test_least_frequent() {
        let input = HashMap::from([(1, 2), (3, 4), (5, 6), (7, 8), (9, 10)]);

        let result = input.least_frequent::<2>();
        let expected = [1, 3];
        assert!(expected.iter().all(|n| result.contains(n)));

        let result = input.least_frequent::<3>();
        let expected = [1, 3, 5];
        assert!(expected.iter().all(|n| result.contains(n)));
    }

    #[test]
    fn test_most_frequent() {
        let input = HashMap::from([(1, 2), (3, 4), (5, 6), (7, 8), (9, 10)]);

        let result = input.most_frequent::<2>();
        let expected = [7, 9];
        assert!(expected.iter().all(|n| result.contains(n)));

        let result = input.most_frequent::<3>();
        let expected = [5, 7, 9];
        assert!(expected.iter().all(|n| result.contains(n)));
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
