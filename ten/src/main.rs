use advent::prelude::*;

#[derive(HasParser, Debug)]
#[parse(after = "\n")]
enum Tile {
    #[parse(string = ".")]
    Path,
    #[parse(string = "#")]
    Crystal,
    #[parse(string = "@")]
    Robot,
    #[parse(string = "S")]
    Shelter,
}

fn movement_cost(region: &Grid<Tile>) -> usize {
    region.positions()
        .filter(|pos| matches!(region.get(pos.0, pos.1).unwrap_or(&Tile::Path), Tile::Robot))
        .map(|(x,y)| find_nearest_shelter_cost(region, x, y))
        .sum()
}

fn find_nearest_shelter_cost(region: &Grid<Tile>, startx: usize, starty: usize) -> usize {
    let mut distance = 0;
    let mut search_tiles = vec![(startx, starty)];
    let mut next_tiles = Vec::new();
    let mut visited = Vec::new();

    loop {
        if distance > 2048 { break;}
        if let Some(current_tile) = search_tiles.pop() {
            if matches!(region.get(current_tile.0, current_tile.1).unwrap_or(&Tile::Crystal), Tile::Shelter) {break}
            visited.push(current_tile);
            if !visited.contains(&(current_tile.0+1, current_tile.1)) && !matches!(region.get(current_tile.0+1, current_tile.1).unwrap_or(&Tile::Path), Tile::Crystal) {next_tiles.push((current_tile.0+1, current_tile.1));}
            if !visited.contains(&(current_tile.0, current_tile.1+1)) && !matches!(region.get(current_tile.0, current_tile.1+1).unwrap_or(&Tile::Path), Tile::Crystal) {next_tiles.push((current_tile.0, current_tile.1+1));}
            if !visited.contains(&(current_tile.0-1, current_tile.1)) && !matches!(region.get(current_tile.0-1, current_tile.1).unwrap_or(&Tile::Path), Tile::Crystal) {next_tiles.push((current_tile.0-1, current_tile.1));}
            if !visited.contains(&(current_tile.0, current_tile.1-1)) && !matches!(region.get(current_tile.0, current_tile.1-1).unwrap_or(&Tile::Path), Tile::Crystal) {next_tiles.push((current_tile.0, current_tile.1-1));}

        } else {
            distance += 1;
            search_tiles = next_tiles;
            next_tiles = Vec::new();
        }
    }

    distance
}

#[part_one]
fn part_one(input: List<Grid<Tile>, SepBy<NewLine>>) -> usize {
    input.iter().map(|region| movement_cost(&region)).product()
}

#[part_two]
fn part_two(_: String) -> &'static str {
    "incomplete"
}

harness!(part_1: 36443889664);