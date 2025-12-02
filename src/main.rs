fn main() {
    let mut end_zeros = 0;
    let mut all_zeros = 0;
    let mut position = 50;
    let stdin = std::io::stdin();
    for turn in stdin.lines() {
        let turn = turn.unwrap();
        let mut turn_chars = turn.chars();
        let direction = turn_chars.next().unwrap();
        let distance: usize = turn_chars.collect::<String>().parse().unwrap();
        match direction {
            'L' => {
                for _ in 0..distance {
                    if position == 0 {
                        position = 99;
                    } else {
                        position -= 1;
                    }
                    if position == 0 {
                        all_zeros += 1;
                    }
                }
            }
            'R' => {
                for _ in 0..distance {
                    if position == 99 {
                        position = 0;
                    } else {
                        position += 1;
                    }
                    if position == 0 {
                        all_zeros += 1;
                    }
                }
            }
            _ => panic!(),
        }
        if position == 0 {
            end_zeros += 1;
        }
    }
    println!("{} {}", end_zeros, all_zeros);
}
