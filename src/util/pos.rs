use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// Grid position where y grows downward, so "up" is -y.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub const UP: Pos = Pos::new(0, -1);
    pub const DOWN: Pos = Pos::new(0, 1);
    pub const LEFT: Pos = Pos::new(-1, 0);
    pub const RIGHT: Pos = Pos::new(1, 0);

    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn dist_sq(&self, other: &Pos) -> i32 {
        (self.x - other.x).pow(2) + (self.y - other.y).pow(2)
    }

    pub fn manhattan(&self, other: &Pos) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn rotate_cw(self) -> Pos {
        Pos::new(-self.y, self.x)
    }

    pub fn rotate_ccw(self) -> Pos {
        Pos::new(self.y, -self.x)
    }

    pub fn neighbors4(self) -> [Pos; 4] {
        [Pos::UP, Pos::RIGHT, Pos::DOWN, Pos::LEFT].map(|d| self + d)
    }

    pub fn neighbors8(self) -> [Pos; 8] {
        [
            Pos::new(-1, -1),
            Pos::new(0, -1),
            Pos::new(1, -1),
            Pos::new(1, 0),
            Pos::new(1, 1),
            Pos::new(0, 1),
            Pos::new(-1, 1),
            Pos::new(-1, 0),
        ]
        .map(|d| self + d)
    }
}

impl Add for Pos {
    type Output = Pos;

    fn add(self, rhs: Self) -> Self::Output {
        Pos::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Pos {
    type Output = Pos;

    fn sub(self, rhs: Self) -> Self::Output {
        Pos::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl AddAssign for Pos {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Pos {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Neg for Pos {
    type Output = Pos;

    fn neg(self) -> Self::Output {
        Pos::new(-self.x, -self.y)
    }
}

impl Mul<i32> for Pos {
    type Output = Pos;

    fn mul(self, rhs: i32) -> Self::Output {
        Pos::new(self.x * rhs, self.y * rhs)
    }
}

impl From<(usize, usize)> for Pos {
    fn from((x, y): (usize, usize)) -> Self {
        Self::new(x as i32, y as i32)
    }
}

impl From<(u32, u32)> for Pos {
    fn from((x, y): (u32, u32)) -> Self {
        Self::new(x as i32, y as i32)
    }
}

impl From<(u64, u64)> for Pos {
    fn from((x, y): (u64, u64)) -> Self {
        Self::new(x as i32, y as i32)
    }
}
