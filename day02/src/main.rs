const INPUT: &str = include_str!("../input.txt");

fn main() -> anyhow::Result<()> {
    let mut waypoints = "roygbv".chars().cycle();
    let mut program = INPUT.trim().chars();
    let mut sum: usize = 0;

    waypoints.next(); // we never look under our feet at first

    while let Some(target) = program.next() {
        loop {
            sum += 1;
            if waypoints.next().unwrap() == target {
                break;
            }
        }
    }

    println!("The first answer is: {sum}");
    Ok(())
}
