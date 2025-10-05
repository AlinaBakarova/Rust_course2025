use add::{check_status, get_task_id, Status, Task};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn it_works() {
    let counter = Rc::new(RefCell::new(0));
    let mut task = Task::new("Task 1".to_string(), Rc::clone(&counter));
    assert_eq!(check_status(&task), &Status::NotStarted);
    task.started();
    assert_eq!(check_status(&task), &Status::InProgress);
    task.complete();
    assert_eq!(check_status(&task), &Status::Done);
}

#[test]
fn task_id_test() {
    let counter = Rc::new(RefCell::new(0));
    let task01 = Task::new("Task 01".to_string(), Rc::clone(&counter));
    let task02 = Task::new("Task 02".to_string(), Rc::clone(&counter));
    let task03 = Task::new("Task 03".to_string(), Rc::clone(&counter));
    assert_eq!(get_task_id(&task01), 1);
    assert_eq!(get_task_id(&task02), 2);
    assert_eq!(get_task_id(&task03), 3);
}

