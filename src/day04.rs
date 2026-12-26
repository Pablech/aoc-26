fn known(input: &str) -> Vec<(usize, u8)> {
    input.bytes().enumerate()
        .filter(|&(_, b)| b != b'?').collect()
}

fn part1(input: &str) -> u32 {
    let s = input.trim();
    let k = known(input);

    if k.is_empty() {
        return 1;
    }

    let mut seen = [false; 256];
    for &(_, b) in &k {
        seen[b as usize] = true;
    }
    let min_l = seen.iter().filter(|&&x| x).count().max(1);

    for l in min_l..=s.len() {
        let mut slot = vec![0u8; l];
        let mut ok = true;
        for &(i, b) in &k {
            let r = i % l;
            if slot[r] != 0 && slot[r] != b {
                ok = false;
                break;
            }
            slot[r] = b;
        }
        if ok {
            return l as u32;
        }
    }
    0
}

fn part2(input: &str) -> u32 {
    let mut s = String::new();
    for i in input.lines() {
        s += i.trim();
    }
    part1(&s)
}

#[cfg(test)]
mod test  {
    use std::iter::zip;

use super::*;
    use crate::read_day;

    const CODES: &str = "
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    ";
    const VALUES: [u32; 6] = [3, 2, 5, 4, 1, 1];
    const EXAMPLE: &str = "
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    ";


    #[test]
    fn test_part1() {
        for (example, value) in zip(CODES.trim().lines(), VALUES) {
            assert_eq!(part1(example.trim()), value);
        }
        let input = read_day(4);
        let mut total = 0;
        for i in input.trim().lines() {
            total += part1(i.trim());
        }
        println!("Day 4 - part 1: {}", total);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 16);
        let input = read_day(4);
        println!("Day 4 - part 2: {}", part2(input.trim()));
    }
}