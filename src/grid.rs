use crate::vec::Vec2;

pub struct Grid<T> {
    items: Vec<Vec<T>>,
}

pub struct GridCell<'a, T> {
    pub item: &'a T,
    pub x: usize,
    pub y: usize,
}

impl<T> Grid<T> {
    pub fn from_input(input: &str, map_fn: fn(c: char) -> T) -> Self {
        Self {
            items: input
                .lines()
                .map(|line| line.chars().map(|ch| map_fn(ch)).collect())
                .collect(),
        }
    }

    pub fn width(&self) -> usize {
        self.items.get(0).map(|row| row.len()).unwrap_or(0)
    }

    pub fn height(&self) -> usize {
        self.items.len()
    }

    pub fn get(&self, coords: Vec2) -> Option<&T> {
        if coords.x < 0 || coords.y < 0 {
            return None;
        }

        self.items
            .get(coords.y as usize)
            .and_then(|row| row.get(coords.x as usize))
    }

    pub fn cells(&self) -> impl Iterator<Item = GridCell<'_, T>> {
        self.items.iter().enumerate().flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(move |(x, item)| GridCell { item, x, y })
        })
    }
}
