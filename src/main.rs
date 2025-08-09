use rand::{Rng, rng, seq::SliceRandom};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tile {
    Floor,
    Wall,
}

#[derive(Debug)]
struct Maze {
    width: usize,
    height: usize,
    start_pos: (usize, usize),
    data: Vec<Tile>,
}

impl Maze {
    fn new(width: usize, height: usize, start_pos: (usize, usize)) -> Self {
        let data = vec![Tile::Wall; width * height];
        Self {
            width,
            height,
            start_pos,
            data,
        }
    }

    fn is_valid(&self, pos: (usize, usize)) -> bool {
        let (x, y) = pos;

        (0..self.width).contains(&x) && (0..self.height).contains(&y)
    }

    fn set_tile(&mut self, pos: (usize, usize), tile: Tile) {
        let (x, y) = pos;
        self.data[x + y * self.width] = tile;
    }

    fn get_tile(&self, pos: (usize, usize)) -> Tile {
        let (x, y) = pos;
        self.data[x + y * self.width]
    }

    fn generate_prim_get_frontier(&self, pos: (usize, usize)) -> Vec<(usize, usize, usize, usize)> {
        let (x, y) = pos;
        let mut frontier = Vec::with_capacity(4);

        if y >= 2 && self.is_valid((x, y - 2)) {
            frontier.push((x, y - 1, x, y - 2));
        }

        if self.is_valid((x, y + 2)) {
            frontier.push((x, y + 1, x, y + 2));
        }

        if x >= 2 && self.is_valid((x - 2, y)) {
            frontier.push((x - 1, y, x - 2, y));
        }

        if self.is_valid((x + 2, y)) {
            frontier.push((x + 1, y, x + 2, y));
        }

        frontier
    }

    fn generate_prim(&mut self) {
        self.set_tile(self.start_pos, Tile::Floor);
        let mut frontier = self.generate_prim_get_frontier(self.start_pos);
        let mut rng = rng();

        while !frontier.is_empty() {
            let rand_i = rng.random_range(0..frontier.len());
            let (wall_x, wall_y, next_x, next_y) = frontier.remove(rand_i);

            if self.is_valid((next_x, next_y)) && self.get_tile((next_x, next_y)) == Tile::Wall {
                self.set_tile((wall_x, wall_y), Tile::Floor);
                self.set_tile((next_x, next_y), Tile::Floor);

                let mut new_walls = self.generate_prim_get_frontier((next_x, next_y));
                frontier.append(&mut new_walls);
            }
        }
    }

    fn generate_rb(&mut self) {
        self.set_tile(self.start_pos, Tile::Floor);
        self.generate_rb_util(self.start_pos);
    }

    fn generate_rb_util(&mut self, pos: (usize, usize)) {
        let (x, y) = pos;
        let mut neighbors = vec![(-1, 0), (1, 0), (0, 1), (0, -1)];
        let mut rng = rng();
        neighbors.shuffle(&mut rng);

        for (dx, dy) in neighbors {
            let next_x = x as i32 + dx * 2;
            let next_y = y as i32 + dy * 2;

            let next_pos = (next_x as usize, next_y as usize);

            if self.is_valid(next_pos) && self.get_tile(next_pos) == Tile::Wall {
                let link_x = (x as i32 + dx) as usize;
                let link_y = (y as i32 + dy) as usize;
                self.set_tile((link_x as usize, link_y as usize), Tile::Floor);
                self.set_tile(next_pos, Tile::Floor);
                self.generate_rb_util(next_pos);
            }
        }
    }
}

fn main() {
    let mut maze = Maze::new(15, 15, (1, 1));
    maze.generate_prim();
    for i in 0..maze.height {
        for j in 0..maze.width {
            print!("{:?}\t", maze.get_tile((j, i)));
        }
        println!();
    }
}
