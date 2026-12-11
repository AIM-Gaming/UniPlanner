// Module tree (don't declare anywhere else)
mod view_semesters;
mod view_courses;
mod view_professors;
mod utils;

use crate::utils::{Professor, Course, Semester, OfficeHours};
use crate::{view_semesters::vsem_display, view_courses::vcrs_display, view_professors::vprof_display};
use std::{collections::BTreeMap, io::stdin};
use chrono::{NaiveTime, Weekday};
// use serde::{Deserialize, Serialize};


fn main() {
    let jofe = Professor {
        name: "Joseph Ferguson".to_string(),
        email: "jofe@ub.edu.bs".to_string(),
        office_hours: vec![OfficeHours{
            day: Weekday::Mon,
            start: NaiveTime::from_hms_opt(14, 30, 0).expect("Invalid time"),
            end: NaiveTime::from_hms_opt(15, 30, 0).expect("Invalid time"),
            loc: None,
        }],
        phone: None,
        rating: 'L',
    };
    let chaker = Professor {
        name: "Chaker Eid".to_string(),
        email: "chaker.eid@ub.edu.bs".to_string(),
        office_hours: vec![OfficeHours{
            day: Weekday::Tue,
            start: NaiveTime::from_hms_opt(5, 0, 0).expect("Invalid time"),
            end: NaiveTime::from_hms_opt(6, 0, 0).expect("Invalid time"),
            loc: Some(String::from("B8")),
        }],
        phone: None,
        rating: 'W',
    };
    let mut professors = vec![jofe, chaker];
    let course = Course {
        code: "MATH169",
        name: "Calculus for Business & Social & Life Sciences",
        semester: "Spring 2026",
        professor: 0,
        grade: "B-",
        completion_status: "Completed",
    };
    let course2 = Course {
        code: "CISB307",
        name: "Database Fundamentals",
        semester: "Spring 2026",
        professor: 1,
        grade: "A",
        completion_status: "In Progress"
    };
    let sem1 = Semester {
        name: "Spring 2026",
        gpa: 3.78,
        courses: vec![&course, &course2]
    };
    let semesters = vec![sem1];
    let courses = vec![&course, &course2];

    loop {
        let tabs = BTreeMap::from([
            (1, "View Semesters"),
            (2, "View Courses"),
            (3, "View Professors"),
            (4, "Add Courses"),
            (5, "Edit Semesters"),
            (6, "Quit"),
        ]);
    
        home_display(&tabs);


        let mut user_in = String::new();
        stdin().read_line(&mut user_in).unwrap();
        let choice = user_in.trim().parse::<i32>();

        match choice {
            Ok(k) => {
                if tabs.contains_key(&k) {
                    match tabs[&k] {
                        "View Semesters" => vsem_display(&semesters, &professors),
                        "View Courses" => vcrs_display(&courses, &professors),
                        "View Professors" => vprof_display(&mut professors, &courses),
                        // Add courses tab (to add more information to the profile)
                        // Edit semesters tab (to edit the information from the semester view)
                        // Other added functionality tabs (grade/gpa estimation)
                        "Quit" => {println!("Thanks for using my app!"); return;}
                        _ => println!("{} tab does not exist", tabs[&k])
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
}

fn home_display(tabs: &BTreeMap<i32, &str>) {
    println!("What do you want to do?");
    for i in tabs.iter().enumerate() {
        let idx = i.1.0;
        let tab = i.1.1;
        print!("[{}] {}", idx, tab);
        if idx <= &2 {print!("\t");} else {print!("\n");}
    }
}

