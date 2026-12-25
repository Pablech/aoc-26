#[derive(Clone)]
struct Example {
    map: &'static str,
    squares: u32,
}

fn examples_p1() -> Vec<Example> {
    let mut out: Vec<Example> = Vec::with_capacity(10);
    let e1 = Example {
        map: "\
            #...#
            .....
            .....
            .....
            #...#
        ",
        squares: 1,
    };
    out.push(e1);

    let e2 = Example {
        map: "\
            .#..#
            .....
            .....
            .#..#
            .....
        ",
        squares: 1,
    };
    out.push(e2);

    let e3 = Example {
        map: "\
            .....
            .....
            .##..
            .##..
            .....
        ",
        squares: 1,
    };
    out.push(e3);

    let e4 = Example {
        map: "\
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        ",
        squares: 1,
    };
    out.push(e4);

    let e5 = Example {
        map:"\
            #..#
            .##.
            .##.
            #..#
        ",
        squares: 2,
    };
    out.push(e5);

    let e6 = Example {
        map: "\
            #...#
            .....
            ..#.#
            .....
            #.#.#
        ",
        squares: 2,
    };
    out.push(e6);

    let e7 = Example {
        map: "\
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
        ",
        squares: 2,
    };
    out.push(e7);

    let e8 = Example {
        map: "\
            .##..
            .##.#
            .....
            #.##.
            ..##.
        ",
        squares: 2,
    };
    out.push(e8);

    let e9 = Example {
        map: "\
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        ",
        squares: 5,
    };
    out.push(e9);

    let e10 = Example {
        map: "\
            #####
            #####
            #####
            #####
            #####
        ",
        squares: 30,
    };
    out.push(e10);

    out
}

fn examples_p2() -> Vec<Example> {
    let mut out: Vec<Example> = Vec::with_capacity(8);
    let e1 = Example {
        map: "\
            #...#
            .....
            .....
            .....
            #...#
        ",
        squares: 1,
    };
    out.push(e1);

    let e2 = Example {
        map: "\
            .#...
            ....#
            .....
            #....
            ...#.
        ",
        squares: 1,
    };
    out.push(e2);

    let e3 = Example {
        map: "\
            ..#..
            .....
            #...#
            .....
            ..#..
        ",
        squares: 1,
    };
    out.push(e3);

    let e4 = Example {
        map: "\
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        ",
        squares: 1,
    };
    out.push(e4);

    let e5 = Example {
        map: "\
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
        ",
        squares: 6,
    };
    out.push(e5);

    let e6 = Example {
        map: "\
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
        ",
        squares: 6,
    };
    out.push(e6);

    let e7 = Example {
        map: "\
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        ",
        squares: 5,
    };
    out.push(e7);

    let e7 = Example {
        map: "\
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        ",
        squares: 196,
    };
    out.push(e7);

    out
}

fn part1(input: &str) -> u32 {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.trim().as_bytes()).collect();
    let height = grid.len();
    let width = grid.first().map_or(0, |r| r.len());

    let mut n: u32 = 0;
    for r in 0..height {
        for c in 0..width {
            if grid[r][c] != b'#' {
                continue;
            }
            let max_side = (height - 1 - r).min(width - 1 - c);
            for s in 1..=max_side {
                if grid[r][c + s] == b'#' 
                    && grid[r + s][c] == b'#' 
                    && grid[r + s][c + s] == b'#' 
                {
                    n += 1;
                }
            }
        }
    }
    n
}

fn part2(input: &str) -> u32 {
    let grid: Vec<&[u8]> = input.lines().map(|l| l.trim().as_bytes()).collect();
    let height = grid.len();
    let width = grid.first().map_or(0, |r| r.len());
    let mut n = 0;

    for r in 0..height {
        for c in 0..width {
            if grid[r][c] != b'#' {
                continue;
            }
            for h in 1..height {
                if r + h >= height || h > c {
                    break;
                }
                let mut i: usize = 0;
                while r + h + i < height && c + i < width {
                    if grid[r + h][c + i] == b'#'
                        && grid[r + i][c - h] == b'#'
                        && grid[r + h + i][c + i - h] == b'#'
                    {
                        n += 1;
                    }
                    i += 1;
                }
            }
        }
    }
    n
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::read_day;

    #[test]
    fn test_part1() {
        let examples = examples_p1();
        for example in examples.iter() {
            assert_eq!(part1(example.map.trim()), example.squares);
        }
        let input = read_day(3);
        println!("Day 3 - part 1: {}", part1(input.trim()));
    }

    #[test]
    fn test_part2() {
        let examples = examples_p2();
        for example in examples.iter() {
            assert_eq!(part2(example.map.trim()), example.squares);
        }
        let input = read_day(3);
        println!("Day 3 - part 2: {}", part2(input.trim()));
    }
}