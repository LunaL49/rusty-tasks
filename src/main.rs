mod task;

use std::io;
use std::fs;
use std::io::ErrorKind;
use task::Task;

fn main() {
    print_menu();
    let mut tasks: Vec<Task> = Vec::new();

    println!("Processing any existing tasks...");

    // read in tasks.txt (if not found, create empty file)
    let content = match fs::read_to_string("tasks.txt") {
        Ok(content) => content,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {
                    fs::write("tasks.txt", "")
                        .expect("Failed to create file.");
                    String::new()
                }
            _ => {
                println!("Something went wrong. {error}");
                String::new()
            }
        }
    };
    
    // parse each line from tasks.txt into "tasks" vector
    for line in content.lines(){
        if let Some((indicator,description)) = line.split_once("|") {
            let mut completed: bool = false;
            match indicator {
                "0" => {}, 
                "1" => {completed = true},
                _ => {
                    println!("Invalid task status detected. Assuming task incomplete.");
                }
            }
            let task = Task::new_from_txt(description.to_string(),completed);
            tasks.push(task);
        } else {
            continue
        }
    }
    println!("Done. Choose an option:"); 

    loop {
        let mut option = String::new();
        io::stdin()
            .read_line(&mut option)
            .expect("Failed to read line.");
        
        match option.trim() {
            "1" => {list_tasks(&tasks)},
            "2" => {add_task(&mut tasks)},
            "3" => {complete_task(&mut tasks)},
            "4" => {remove_task(&mut tasks)},
            "5" => {
                println!("Saving tasks...");
                save_tasks(&tasks);
                println!("Done. Goodbye!");
                break
            },
            _ => println!("Unknown command"),
        }
        println!("\n");
        println!("Choose an option:");
    }
}

fn print_menu() {
    println!("=== Rusty Tasks ===");
    println!("\n");
    println!("1. List tasks");
    println!("2. Add task");
    println!("3. Complete task");
    println!("4. Remove task");
    println!("5. Quit");
    println!("\n");
    println!("Choose an option:");
}

fn list_tasks(list: &Vec<Task>) {
    // print "tasks" vector
    for (index, task) in list.iter().enumerate() {
        task.print_task(index + 1);
    }
}

fn add_task(list: &mut Vec<Task>) {
    println!("Enter task description:");

    // take in user input for new task
    let mut temp: String = String::new();
    io::stdin()
        .read_line(&mut temp)
        .expect("Failed to parse input.");
    let temp = temp.trim().to_string();

    // add new task to "tasks" vector
    list.push(Task::new(temp));
    println!("Task added!")
}

fn complete_task(list: &mut Vec<Task>) {
    println!("Select task number to complete:");

    // take in user input for task
    let mut choice: String = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to parse input.");
    
    // parse user's choice
    if let Ok(n) = choice.trim().parse::<usize>() {
        
        let selected_task = n;

        // complete selected task
        if let Some(task) = list.get_mut(selected_task - 1) {
            task.complete();
            println!("Completed task <{}>.", task.description)
        } else {
            println!("This task number does not exist.")
        }

    } else {
        println!("Please enter a valid number.")
    }
}

fn remove_task(list: &mut Vec<Task>) {
    println!("Select task number to remove:");

    // take in user input for task
    let mut choice: String = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to parse input.");
    
    // parse user's choice
    if let Ok(n) = choice.trim().parse::<usize>() {
        
        let selected_task = n;

        // remove selected task
        if let Some(task) = list.get(selected_task - 1) {
            println!("Removed task <{}>.", task.description);
            let _tasks = list.remove(selected_task - 1);
        } else {
            println!("This task number does not exist.")
        }

    } else {
        println!("Please enter a valid number.")
    }
}

fn save_tasks(list: &Vec<Task>) {
    let mut new_contents = String::new();
    for item in list{
        if item.completed {
            let description = item.description.clone();
            let line = format!("1|{description}\n");
            new_contents.push_str(&line);
        } else {
            let description = item.description.clone();
            let line = format!("0|{description}\n");
            new_contents.push_str(&line);
        }
    }
    fs::write("tasks.txt", new_contents)
        .expect("Could not write to file.");
}