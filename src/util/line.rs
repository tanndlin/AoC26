use crate::util::Pos;

pub struct Line {
    pub a: Pos,
    pub b: Pos,
}

impl Line {
    pub fn new(a: Pos, b: Pos) -> Self {
        Self { a, b }
    }

    pub fn dir_vector(&self) -> Pos {
        self.b - self.a
    }

    /// Rotates about A
    pub fn rotate_cw(&self) -> Line {
        Line::new(self.a, self.a + self.dir_vector().rotate_cw())
    }

    /// Rotates about A
    pub fn rotate_ccw(&self) -> Line {
        Line::new(self.a, self.a + self.dir_vector().rotate_ccw())
    }
}
