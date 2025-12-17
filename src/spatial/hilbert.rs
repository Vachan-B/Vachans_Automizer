/// Iterator for generating Hilbert Curve coordinates.
/// Used to linearize 2D data while preserving locality.
pub struct HilbertWalker {
    n: u32, // Order of curve (2^n x 2^n grid)
    curr: u32,
    max: u32,
}

impl HilbertWalker {
    pub fn new(n: u32) -> Self {
        Self {
            n,
            curr: 0,
            max: 1 << (2 * n),
        }
    }
}

impl Iterator for HilbertWalker {
    type Item = (u32, u32);

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr >= self.max {
            return None;
        }

        let mut t = self.curr;
        let mut x = 0;
        let mut y = 0;
        
        // Hilbert mapping algorithm
        for s in (0..self.n).map(|i| 1 << i) {
            let rx = 1 & (t / 2);
            let ry = 1 & (t ^ rx);
            
            // Rotate/flip
            if ry == 0 {
                if rx == 1 {
                    x = s - 1 - x;
                    y = s - 1 - y;
                }
                // Swap x and y
                let temp = x;
                x = y;
                y = temp;
            }
            
            x += s * rx;
            y += s * ry;
            t /= 4;
        }

        self.curr += 1;
        Some((x, y))
    }
}
