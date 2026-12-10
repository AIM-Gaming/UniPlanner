use crate::utils::{Course, Professor, read_usize, course_view};

pub fn vcrs_display(vc: &[&Course], profs: &[Professor]) {
    println!("COURSES VIEW\n---------------------------------------");
    if vc.is_empty() {println!("NO COURSES!"); return;}

    loop {
        for (i, c) in vc.iter().enumerate() {
            println!("[{}] {} - {}\nSemester: {}\n", i + 1, c.code, c.name, c.semester);
        }
        println!("[{}] Go back", vc.len() + 1);
        match read_usize() {
            Ok(num) => {
                if num <= vc.len() {
                    loop {
                        course_view(vc[num - 1], profs);
                        println!("[1] Go back");
                        match read_usize() {
                            Ok(num) => {
                                if num == 1 {
                                    break;
                                } else {println!("Enter 1 to go back."); continue;}
                            },
                            Err(e) => {println!("Enter 1 to go back. Error: {}", e); continue;}
                        }
                    }
                } else if num == vc.len() + 1 {
                    break;
                }
                else {println!("Enter a valid numbe from the options given."); continue;}
            },
            Err(e) => {eprintln!("Choose a number from the provided options. Error: {}", e); continue;},
        }
    }
    
}
