use std::io;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub enum Status {
    NotStarted,
    InProgress,
    Done,
}

pub enum Error{
    NotInProgress,
}

#[derive(Debug)]
pub struct Task {
    name: String,
    description: String,
    id: usize,
    status: Status,
}


impl Task {
    pub fn new(name: String, counter: Rc<RefCell<usize>>) -> Self {        
        let id = {
            let mut count = counter.borrow_mut();
            *count += 1;
            *count
        };

        Self {
            name,
            description: String::new(),
            id,
            status: Status::NotStarted,
        }
    }

    pub fn complete(&mut self) -> Result<(), Error> {
        match self.status {
            Status::InProgress => {
                self.status = Status::Done;
                println!("Status changed: task {:?} completed", self.name);
                Ok(())
            }
            Status::Done => {
                println!("Already Done!");
                Ok(())
            }
            Status::NotStarted => {
                println!(
                    "The task {:?} has not been started. Do you want to complete [Y/n]?",
                    self.name
                );
                let mut input = String::new();
                let _ = io::stdin().read_line(&mut input);
                if input.trim().eq_ignore_ascii_case("Y") {
                    self.status = Status::Done;
                    println!("Status changed: task {:?} completed", self.name);
                    Ok(())
                } else {
                    Err(Error::NotInProgress)
                }
            }
        }
    }


    pub fn started(&mut self) {
        self.status = Status::InProgress;
    }

    pub fn add_description(&mut self, description: Option<String>) {
        if let Some(desc) = description {
            self.description = desc;
        } else {
            self.description = String::new();
        }
    }

    pub fn get_description(&self) -> Option<&String> {
        if self.description.is_empty() {
            None
        } else {
            Some(&self.description)
        }
    }

    pub fn map_status<F>(&self, f: F) -> Status
    where
        F: FnOnce(&Status) -> Status,
    {
        f(&self.status)
    }
    


}

pub fn check_status(task: &Task) -> &Status {
    &task.status
}

pub fn get_task_id(task: &Task) -> usize{
    task.id
}

pub fn get_task_id_or(task: Option<&Task>, default: usize) -> usize {
    task.map(|t| t.id).unwrap_or(default)
}


pub fn complete_tasks(tasks: &mut [Task]) -> Result<(), Error> {
    for task in tasks {
        task.complete()?; 
    }
    Ok(())
}

