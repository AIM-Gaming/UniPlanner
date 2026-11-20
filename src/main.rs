use std::{collections::HashMap, io::stdin};

fn main() {
    println!("What do you want to do?");
    let num: i32 = 6;
    home_display(num);
    // has_courses;

    let mut tabs = HashMap::new();
    tabs.insert(1, "View Semesters");
    tabs.insert(2, "View Courses");
    tabs.insert(3, "View Professors");
    tabs.insert(4, "Add Courses");
    tabs.insert(5, "Edit Semesters");
    tabs.insert(6, "Quit");

    let mut user_in = String::new();
    stdin().read_line(&mut user_in).unwrap();
    let choice = user_in.trim().parse::<i32>();

    match choice {
        Ok(k) => {
            if tabs.contains_key(&k) {
                if tabs[&k] == "Quit" {
                    println!("Thanks for using my app!");
                    return;
                } else {
                    println!("Opening {} tab", tabs[&k]);
                }
            } else {
                println!("Enter one of the provided numbers.");
            }
        },
        Err(err) => {
            eprintln!("Enter a valid number. ERROR: {}", err); 
            return;
        },
    }
}

fn home_display(i: i32) {
    println!("[1] View Semesters\t[2] View Courses\t[3] View Professors\n[4] Add Courses\n[5] Edit Semesters\n[{}] Quit", i);
}

fn vsem_display() {
    
}