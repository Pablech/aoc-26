#![allow(dead_code, unused_imports)]
pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;

use std::env;
use std::fs;

pub fn read_day(day: u8) -> String {
    let root = env::current_dir()
        .expect("Error to read current dir")
        .ancestors()
        .find(|dir| dir.join("Cargo.toml").exists())
        .expect("Cargo.toml not found")
        .to_path_buf();

    let path = root.join("inputs").join(format!("day{:02}.txt", day));
    
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("Error to read {:?}: {}", path, e))
}