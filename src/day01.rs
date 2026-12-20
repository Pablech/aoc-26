use std::collections::HashMap;

fn part1(input: &str) -> u32 {
    let nums: Vec<u32> = input
        .lines()
        .filter_map(|l| l.trim().parse().ok())
        .collect();
    
    let mut count: HashMap<u32, u32> = HashMap::new();
    for n in nums {
        *count.entry(n).or_insert(0) += 1;
    }
    let mut order: Vec<_> = count.into_iter().collect();
    order.sort_by(|a, b| b.1.cmp(&a.1));

    let mut total: u32 = order[0].0;
    for i in 1..=2 {
        total *= order[i].0;
    }
    total
}

fn part2(input: &str) -> u32 {
    let nums: Vec<u32> = input
        .lines()
        .filter_map(|l| l.trim().parse().ok())
        .collect();
    let mut count: HashMap<u32, u32> = HashMap::new();
    for n in nums {
        *count.entry(n).or_insert(0) += 1;
    }
    let mut order: Vec<_> = count.into_iter().collect();
    order.sort_by(|a, b| a.1.cmp(&b.1));

    let mut total: u32 = order[0].0;
    for i in 1..=2 {
        total *= order[i].0;
    } 
    total
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::read_day;

    const EXAMPLE: &str = "\
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    ";
    
    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
        let input = read_day(1);
        println!("Day 1 - part 1: {}", part1(&input));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
        let input = read_day(1);
        println!("Day 1 - part 2: {}", part2(&input));
    }
}