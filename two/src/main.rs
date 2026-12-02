use advent::prelude::*;

#[part_one]
fn part_one(input: Vec<char>) -> usize {
    let mut pointer = Color::R;
    let mut distance = 0;
    for c in input.iter() {
        loop {
            pointer = pointer.next();
            distance += 1;
            if pointer.to_char() == *c {break;}
        }
    }
    distance
}

#[part_two]
fn part_two(mut input: Vec<char>) -> usize {
    input.sort_by_key(|col| to_priority(col));
    let mut pointer = Color::R;
    let mut distance = 0;
    for c in input.iter() {
        loop {
            pointer = pointer.next();
            distance += 1;
            if pointer.to_char() == *c {break;}
        }
    }
    distance
}

#[derive(Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    fn next(&self) -> Color {
        match self {
            Color::R => Color::O,
            Color::O => Color::Y,
            Color::Y => Color::G,
            Color::G => Color::B,
            Color::B => Color::V,
            Color::V => Color::R
        }
    }

    fn to_char(&self) -> char {
        match self {
            Color::R => 'r',
            Color::O => 'o',
            Color::Y => 'y',
            Color::G => 'g',
            Color::B => 'b',
            Color::V => 'v',
        }
    }

}

    fn to_priority(c: &char) -> usize {
        match *c {
            'r' => 0,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            _ => todo!(),
        }
    }

harness!(part_1: 3960, part_2: 6445);