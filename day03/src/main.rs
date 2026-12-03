use ndarray::{Array2, Axis};

const INPUT: &str = include_str!("../input.txt");

fn main() -> anyhow::Result<()> {
    let map = {
        let columns = INPUT.lines().next().unwrap().chars().count();
        let rows = INPUT.lines().count();

        let mut array = Array2::default((rows, columns));
        for (y, line) in INPUT.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                array[[y, x]] = c;
            }
        }

        array
    };

    let mut count = 0;
    for (y, line) in map.axis_iter(Axis(0)).enumerate() {
        for (x, _) in line.iter().enumerate().filter(|&(_, &c)| c == '#') {
            for (size, _) in line
                .iter()
                .skip(x + 1)
                .enumerate()
                .filter(|&(_, &c)| c == '#')
            {
                let size = size + 1; // because enumerate starts at 0
                count += (map.get([y + size, x]) == Some(&'#')
                    && map.get([y + size, x + size]) == Some(&'#'))
                    as usize;
            }
        }
    }

    println!("First answer is: {count}");

    Ok(())
}
