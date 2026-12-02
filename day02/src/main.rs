use std::{collections::HashMap, str};

const INPUT: &str = include_str!("../input.txt");

fn main() -> anyhow::Result<()> {
    // --- First Answer

    let program = INPUT.trim().chars();
    let score = execute_instructions(program);
    println!("The first answer is: {score}");

    // --- Second Answer

    let mut available_instructions = HashMap::<_, usize>::new();
    for instruction in INPUT.trim().chars() {
        *available_instructions.entry(instruction).or_default() += 1;
    }

    let best_instructions = {
        let mut best = HashMap::<_, Vec<_>>::new();
        let cycle = || "roygbv".chars().rev().cycle();
        best.insert('r', cycle().skip(5).take(6).collect()); // roygbv
        best.insert('o', cycle().skip(4).take(6).collect()); // oygbvr
        best.insert('y', cycle().skip(3).take(6).collect()); // ygbvro
        best.insert('g', cycle().skip(2).take(6).collect()); // gbvroy
        best.insert('b', cycle().skip(1).take(6).collect()); // bvroyg
        best.insert('v', cycle().skip(0).take(6).collect()); // vroygb
        best
    };

    let mut optimized_program = Vec::new();
    let mut waypoints = "roygbv".chars().cycle();
    while !available_instructions.is_empty() {
        let current_instruction = waypoints.next().unwrap();
        for best in &best_instructions[&current_instruction] {
            if let Some(count) = available_instructions.remove(best) {
                optimized_program.extend(std::iter::repeat(*best).take(count));
            }
        }
    }

    let score = execute_instructions(optimized_program);
    println!("The second answer is: {score}");

    Ok(())
}

fn execute_instructions(program: impl IntoIterator<Item = char>) -> usize {
    let mut waypoints = "roygbv".chars().cycle();
    waypoints.next(); // we never look under our feet at first

    let mut program = program.into_iter();

    let mut sum: usize = 0;
    while let Some(target) = program.next() {
        loop {
            sum += 1;
            if waypoints.next().unwrap() == target {
                break;
            }
        }
    }

    sum
}
