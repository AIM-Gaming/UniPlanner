use crate::utils::{Semester, Professor, read_usize, course_view};

pub fn vsem_display(sems: &[Semester], profs: &[Professor]) {
    println!("SEMESTERS VIEW\n---------------------------------------");
    if sems.is_empty() {println!("NO SEMESTERS"); return;}
    loop {
        for (i, s) in sems.iter().enumerate() {
            println!("{} [{}]\t\t GPA: {}\nCourses ({}):", s.name, i+1, s.gpa, s.courses.len());
            for c in s.courses.iter() {
                println!("  {} - {}\n", c.code, c.name);
            }
        }
        println!("\nGo back [{}]", sems.len() + 1);
        match read_usize() {
            Ok(idx) => {
                /*
                    Index vectors and arrays with 'usize' with no reference. You can copy the number received through user input
                    because it's cheap. You have to BORROW for stuff like HashMaps because a key could be something costly like a long
                    String type, so it opts to simply look at the memory address of the key instead of copying and comparing it.
                */
                if idx <= sems.len() {
                    loop {                    
                        let s = &sems[idx - 1];
                        println!("{}\t\t GPA: {}\nCourses ({}):", s.name, s.gpa, s.courses.len());
                        for (i, c) in s.courses.iter().enumerate() {
                            println!("  [{}] {} - {}\n", i + 1, c.code, c.name);
                        }
                        println!("Go back [{}]", s.courses.len() + 1);
                        
                        match read_usize() {
                            Ok(idx) => {
                                if idx <= s.courses.len() {
                                    loop {
                                        course_view(&s.courses[idx - 1], profs);
                                        println!("Go back [1]");

                                        match read_usize() {
                                            Ok(num) => break if num == 1 {()} else {println!("Enter 1 to go back."); continue;},
                                            Err(error) => {eprintln!("Enter 1 to go back. Error: {}", error); continue;},
                                        }
                                    }
                                } else if idx == s.courses.len() + 1 {
                                    break;
                                } else {println!("Select a number within the bounds of the provided numbers."); continue;}
                            },
                            Err(e) => {
                                println!("Input a number within the bounds of the provided numbers. Error: {}", e); 
                                continue;
                            },
                        }
                    }
                } else if idx == sems.len() + 1 {
                    break;
                } else {
                    println!("Select a number within the bounds of the provided numbers.");
                    continue;
                }
            },
            Err(e) => {eprintln!("Select a valid number. Error: {}", e); continue;},
        }
    }
}