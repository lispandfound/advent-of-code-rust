use ndarray::{Array1, Array2, azip};
advent_of_code::solution!(7);

pub fn read_input(input: &str) -> (Array1<usize>, Array2<u8>) {
    let lines: Vec<&str> = input.trim_ascii().lines().collect();
    let rows = lines.len();
    let cols = lines[0].len();

    // 1. Find 'S' in the first line for the initial state
    let mut init = Array1::zeros(cols);
    if let Some(j) = lines[0].find('S') {
        init[j] = 1;
    }

    // 2. Build the grid using from_shape_fn
    // We skip the first line (the 'S' line)
    let grid = Array2::from_shape_fn((rows - 1, cols), |(i, j)| {
        if lines[i + 1].as_bytes()[j] == b'^' {
            1
        } else {
            0
        }
    });

    (init, grid)
}

pub fn part_one(input: &str) -> Option<u64> {
    let (mut state, grid) = read_input(input);
    let mut total_splits = 0;

    for row in grid.rows() {
        let mut next_state = Array1::zeros(state.len());

        // azip! is highly ergonomic for row-wise logic
        azip!((index j, &ray in &state, &splitter in &row) {
            if ray > 0 {
                if splitter == 1 {
                    total_splits += 1;
                    // Boundary checks are cleaner with .get_mut() or checked math
                    if j > 0 { next_state[j - 1] = 1; }
                    if j + 1 < next_state.len() { next_state[j + 1] = 1; }
                } else {
                    next_state[j] = 1;
                }
            }
        });
        state = next_state;
    }
    Some(total_splits)
}

pub fn part_two(input: &str) -> Option<usize> {
    let (mut state, grid) = read_input(input);

    for row in grid.rows() {
        let mut next_state = Array1::zeros(state.len());

        azip!((index j, &count in &state, &splitter in &row) {
            if count > 0 {
                if splitter == 1 {
                    if j > 0 { next_state[j - 1] += count; }
                    if j + 1 < next_state.len() { next_state[j + 1] += count; }
                } else {
                    next_state[j] += count;
                }
            }
        });
        state = next_state;
    }
    Some(state.sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
