use ndarray::prelude::*;

advent_of_code::solution!(6);

enum Operation {
    Add,
    Multiply,
}

fn read_input(input: &str) -> (Vec<Vec<usize>>, Vec<Operation>) {
    let lines: Vec<&str> = input.lines().collect();
    let mut nums = vec![];
    for line in lines.iter().take(lines.len() - 1) {
        nums.push(
            line.trim_ascii()
                .split_ascii_whitespace()
                .map(|w| w.parse().unwrap())
                .collect(),
        );
    }
    let op_line = lines[lines.len() - 1];
    let ops = op_line
        .bytes()
        .filter_map(|c| {
            if c == b'*' {
                Some(Operation::Multiply)
            } else if c == b'+' {
                Some(Operation::Add)
            } else {
                None
            }
        })
        .collect();
    (nums, ops)
}

fn read_input_grid(input: &str) -> (Array2<u8>, Vec<Operation>) {
    let lines: Vec<&str> = input.lines().collect();
    let rows = lines.len() - 1;
    let columns = lines[0].len();
    // Set fortran order to make memory usage more efficient for column-based lookup
    let grid: Array2<u8> = Array2::from_shape_fn((rows, columns).set_f(true), |(i, j)| {
        let c = lines[i].bytes().nth(j).unwrap();
        if c.is_ascii_digit() { c - b'0' } else { 255 }
    });

    let op_line = lines[lines.len() - 1];
    let ops = op_line
        .bytes()
        .filter_map(|c| {
            if c == b'*' {
                Some(Operation::Multiply)
            } else if c == b'+' {
                Some(Operation::Add)
            } else {
                None
            }
        })
        .collect();
    (grid, ops)
}
pub fn part_one(input: &str) -> Option<usize> {
    let (nums, ops) = read_input(input);
    Some(
        ops.iter()
            .enumerate()
            .map(|(i, op)| match op {
                Operation::Multiply => nums.iter().fold(1, |acc, x| x[i] * acc),
                Operation::Add => nums.iter().fold(0, |acc, x| x[i] + acc),
            })
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<usize> {
    let (grid, ops) = read_input_grid(input);
    let (_, columns) = grid.dim();
    let mut terms = (0..columns).map(|i| {
        grid.column(i)
            .iter()
            .filter(|&&x| x < 255)
            .map(|&x| x as usize)
            .reduce(|acc, x| acc * 10 + x)
    });
    Some(
        ops.iter()
            .map(|op| {
                let batch = terms.by_ref().take_while(|x| x.is_some()).flatten();
                match op {
                    Operation::Add => batch.sum::<usize>(),
                    Operation::Multiply => batch.product(),
                }
            })
            .sum(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4277556));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3263827));
    }
}
