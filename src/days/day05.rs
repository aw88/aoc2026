use std::collections::HashSet;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Val(usize),
    Mul(usize),
    Div(usize),
    AToB(usize, usize),
    Oct,
    Bksp,
}

impl Button {
    pub fn apply(&self, input: usize) -> usize {
        match self {
            Button::Val(n) => {
                if input == 0 {
                    *n
                } else {
                    input * 10 + *n
                }
            }
            Button::Mul(n) => input * n,
            Button::Div(n) => input / n,
            Button::AToB(a, b) => input
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap_or(input),
            Button::Oct => format!("{input:o}").parse::<usize>().unwrap_or(input),
            Button::Bksp => input / 10,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct ParseButtonError(String);

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix("[")
            .and_then(|t| t.strip_suffix("]"))
            .ok_or_else(|| ParseButtonError(format!("missing brackets in '{s}'")))?;

        if let Some((from_str, to_str)) = inner.split_once("->") {
            let from = from_str
                .parse::<usize>()
                .map_err(|_| ParseButtonError(format!("invalid start number in '{s}'")))?;
            let to = to_str
                .parse::<usize>()
                .map_err(|_| ParseButtonError(format!("invalid end number in '{s}'")))?;
            return Ok(Button::AToB(from, to));
        }

        let parse_num = |raw: &str| {
            raw.parse::<usize>()
                .map_err(|_| ParseButtonError(format!("invalid number in '{s}'")))
        };

        if let Some(rest) = inner.strip_prefix('*') {
            parse_num(rest).map(Button::Mul)
        } else if let Some(rest) = inner.strip_prefix('/') {
            parse_num(rest).map(Button::Div)
        } else if inner == "oct" {
            Ok(Button::Oct)
        } else if inner == "bksp" {
            Ok(Button::Bksp)
        } else {
            parse_num(inner).map(Button::Val)
        }
    }
}

fn combinations(buttons: &[Button], length: usize) -> Vec<Vec<Button>> {
    if length == 0 {
        return vec![vec![]];
    }
    if buttons.is_empty() {
        return vec![];
    }

    let mut results = Vec::new();
    let mut current = Vec::with_capacity(length);

    fn backtrack(
        buttons: &[Button],
        length: usize,
        current: &mut Vec<Button>,
        results: &mut Vec<Vec<Button>>,
    ) {
        if current.len() == length {
            results.push(current.clone());
            return;
        }

        for btn in buttons {
            current.push(*btn);
            backtrack(buttons, length, current, results);
            current.pop();
        }
    }

    backtrack(buttons, length, &mut current, &mut results);
    results
}

fn parse_input(input: &str) -> Result<Vec<Button>, ParseButtonError> {
    input.split_whitespace().map(Button::from_str).collect()
}

pub fn part1(input: &str) -> usize {
    let buttons = parse_input(input).unwrap();

    combinations(&buttons, 3)
        .into_iter()
        .map(|command| command.into_iter().fold(0, |acc, n| n.apply(acc)))
        .collect::<HashSet<usize>>()
        .into_iter()
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_button() {
        assert_eq!(Button::from_str("[5]").unwrap(), Button::Val(5));
        assert_eq!(Button::from_str("[*3]").unwrap(), Button::Mul(3));
        assert_eq!(Button::from_str("[/7]").unwrap(), Button::Div(7));
        assert_eq!(Button::from_str("[1->8]").unwrap(), Button::AToB(1, 8));
        assert_eq!(Button::from_str("[oct]").unwrap(), Button::Oct);
        assert_eq!(Button::from_str("[bksp]").unwrap(), Button::Bksp);
    }

    #[test]
    fn test_parse_input() {
        let input = "[9] [9] [9]";
        assert_eq!(parse_input(input).unwrap(), vec![Button::Val(9); 3]);

        let input = "[*1] [2] [*3] [1->2]";
        let expected = vec![
            Button::Mul(1),
            Button::Val(2),
            Button::Mul(3),
            Button::AToB(1, 2),
        ];
        assert_eq!(parse_input(input).unwrap(), expected);
    }

    #[test]
    fn test_combinations() {
        let buttons = vec![Button::Val(1), Button::Val(2), Button::Val(3)];
        let result = combinations(&buttons, 2);
        let expected = vec![
            vec![Button::Val(1), Button::Val(1)],
            vec![Button::Val(1), Button::Val(2)],
            vec![Button::Val(1), Button::Val(3)],
            vec![Button::Val(2), Button::Val(1)],
            vec![Button::Val(2), Button::Val(2)],
            vec![Button::Val(2), Button::Val(3)],
            vec![Button::Val(3), Button::Val(1)],
            vec![Button::Val(3), Button::Val(2)],
            vec![Button::Val(3), Button::Val(3)],
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_apply_button() {
        let button = Button::Val(5);
        assert_eq!(button.apply(0), 5);
        assert_eq!(button.apply(1), 15);
        assert_eq!(button.apply(12), 125);

        let button = Button::Mul(5);
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(1), 5);
        assert_eq!(button.apply(12), 60);

        let button = Button::Div(7);
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(35), 5);
        assert_eq!(button.apply(118), 16);
        assert_eq!(button.apply(16), 2);

        let button = Button::Oct;
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(7), 7);
        assert_eq!(button.apply(8), 10);
        assert_eq!(button.apply(123), 173);
        assert_eq!(button.apply(173), 255);

        let button = Button::AToB(1, 8);
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(101), 808);

        let button = Button::Bksp;
        assert_eq!(button.apply(0), 0);
        assert_eq!(button.apply(5), 0);
        assert_eq!(button.apply(15), 1);
        assert_eq!(button.apply(15052), 1505);
    }

    #[test]
    fn test_part1_result() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input), 4268);
    }
}
