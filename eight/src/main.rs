use advent::prelude::*;

#[derive(HasParser, Debug)]
#[parse(sep_by = "\n")]
struct Input {
    #[parse(before = "Seed: ")]
    seed: Vec<char>,
    #[parse(before = "Password start: ")]
    startpos: usize,
    #[parse(before  = "Password length: ")]
    passlen: usize,
}

#[part_one]
fn part_one(input: Input) -> String {
    let mut current = input.seed;
    let mut next = current.clone();
    let targetlen = input.startpos + input.passlen + 1;
    let mut round = 0;
    while current.len() < targetlen {
        let chunk = &current[round..(round*2+1)];
        for c in chunk.iter().rev() {
            next.push(*c);
        }
        current = next.clone();
        round += 1;
    }

    current[(input.startpos - 1)..(input.startpos + input.passlen - 1)].to_vec().iter().collect()
}

#[part_two]
fn part_two(_: String) -> &'static str {
    "incomplete"
}

harness!(part_1: "pwdqrbdgkpbqrgkp");