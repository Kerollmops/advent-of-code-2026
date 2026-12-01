const INPUT: &str = include_str!("../input.txt");

fn main() -> anyhow::Result<()> {
    let mut numbers = INPUT
        .lines()
        .map(|l| l.parse().map_err(Into::into))
        .collect::<anyhow::Result<Vec<u32>>>()?;
    numbers.sort_unstable();

    let mut number_groups: Vec<_> = numbers.chunk_by(|a, b| a == b).collect();
    number_groups.sort_unstable_by(|a, b| a.len().cmp(&b.len()).reverse());

    let first_number = number_groups[0][0];
    let second_number = number_groups[1][0];
    let third_number = number_groups[2][0];
    let answer = first_number * second_number * third_number;

    // --- First Answer ---

    println!("The first anwser is: {}", answer);

    // --- Second Answer ---

    number_groups.sort_unstable_by_key(|s| s.len());

    let first_number = number_groups[0][0];
    let second_number = number_groups[1][0];
    let third_number = number_groups[2][0];
    let answer = first_number * second_number * third_number;

    println!("The second anwser is: {}", answer);

    Ok(())
}
