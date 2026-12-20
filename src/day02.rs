fn indx(ch: char) -> i32 {
    match ch {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("erro char: {}", ch),
    }
}

fn distance(j: i32, i: i32) -> i32 {
    let dist = (j - i + 6) % 6;
    if dist == 0 { 6 } else { dist }
}

fn part1(input: &str) -> i32 {
    let mut curr = indx('r');
    let mut total: i32 = 0;

    for ch in input.chars() {
        let target = indx(ch);
        total += distance(target, curr);
        curr = target;
    }
    total
}

fn part2(input: &str) -> i32 {
    let mut rest: Vec<char> = input.chars().collect();
    let mut curr = indx('r');
    let mut total: i32 = 0;

    while !rest.is_empty() {
        let mut best = 0;
        let mut best_dist = distance(indx(rest[0]), curr);

        for i in 1..rest.len() {
            let dist = distance(indx(rest[i]), curr);
            if dist > best_dist {
                best_dist = dist;
                best = i;
            }
        }
        let ch = rest.remove(best);
        total += best_dist;
        curr = indx(ch);
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::read_day;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
        let input = read_day(2);
        println!("Day 2 - part 1: {}", part1(input.trim()));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
        let input = read_day(2);
        println!("Day 2 - part 2: {}", part2(input.trim()))
    }
}