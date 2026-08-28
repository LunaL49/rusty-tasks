pub struct Task {
    pub description: String,
    pub completed: bool
}

impl Task {
    pub fn print_task(&self, number: usize) {
        if self.completed {
            println!("{}. [x] {}", number, self.description);
        } else {
            println!("{}. [ ] {}", number, self.description);
        }
    }

    pub fn new(description: String) -> Task {
        Task {
            description,
            completed: false,
        }
    }

    pub fn new_from_txt(description: String, completed: bool) -> Task {
        Task {
            description,
            completed
        }
    }

    pub fn complete(&mut self) {
        self.completed = true;
    }
}