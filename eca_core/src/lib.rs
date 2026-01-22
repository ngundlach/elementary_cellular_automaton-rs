pub struct ElementaryCellularAutomaton {
    rule: u8,
    current_generation: Vec<u8>,
    next_generation: Vec<u8>,
    current_generation_count: u32,
}

impl ElementaryCellularAutomaton {
    pub fn create_next_gen(&mut self) {
        let len = self.current_generation.len();
        // let mut next_gen: Vec<u8> = Vec::with_capacity(len);
        for (i, &center) in self.current_generation.iter().enumerate() {
            let left = self.current_generation[(i + len - 1) % len];
            let right = self.current_generation[(i + 1) % len];
            let idx = (left << 2) | (center << 1) | right;
            let new_val = (self.rule >> idx) & 1;
            // next_gen.push(new_val);
            self.next_generation[i] = new_val;
        }
        // self.current_generation = next_gen;
        std::mem::swap(&mut self.current_generation, &mut self.next_generation);
        self.current_generation_count += 1;
    }

    pub fn get_current_gen(&self) -> &[u8] {
        &self.current_generation
    }

    pub fn current_gen_count(&self) -> u32 {
        self.current_generation_count
    }

    pub fn reset(&mut self) {
        let width = self.current_generation.len();
        self.current_generation = Self::first_gen(width);
        self.current_generation_count = 0;
    }

    pub fn new(rule: u8, width: usize) -> ElementaryCellularAutomaton {
        assert!(width > 0);
        ElementaryCellularAutomaton {
            rule,
            current_generation: Self::first_gen(width),
            next_generation: vec![0; width],
            current_generation_count: 0,
        }
    }

    fn first_gen(width: usize) -> Vec<u8> {
        let mut first_gen: Vec<u8> = vec![0; width];
        first_gen[width / 2] = 1;
        first_gen
    }
}
