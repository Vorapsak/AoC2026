use advent::prelude::*;

#[derive(HasParser, Debug)]
enum Square{
    #[parse(string = ".")]
    Ground,
    #[parse(string = "#")]
    Tree,
}

fn count_squares(grid: &Grid<Square>, len: usize) -> usize {
    let mut squares = 0;
    for tl_x in 0..grid.width()-len {
        for tl_y in 0..grid.height()-len {
            if check_square(grid, tl_x, tl_y, len) {
                squares += 1;
            }
        }
    }
    squares
}

fn check_square(grid: &Grid<Square>, tl_x: usize, tl_y: usize, len: usize) -> bool{
    matches!(grid.get(tl_x, tl_y), Some(Square::Tree)) && 
    matches!(grid.get(tl_x + len, tl_y), Some(Square::Tree)) &&
    matches!(grid.get(tl_x, tl_y + len), Some(Square::Tree)) && 
    matches!(grid.get(tl_x + len, tl_y + len), Some(Square::Tree))
}

#[part_one]
fn part_one(input: Grid<Square>) -> usize {
    let mut total_squares = 0;
    for side_len in 1..input.width() {
        total_squares += count_squares(&input, side_len);
    }
    total_squares
}

#[part_two]
fn part_two(_: String) -> &'static str {
    "incomplete"
}

harness!();