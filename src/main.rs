// Module tree (don't declare anywhere else)
mod view_semesters;
mod view_courses;
mod view_professors;
mod utils;

use crate::utils::{
    Professor, Course, Semester, OfficeHours, PhoneNumber, 
    read_usize, prompt
};
use crate::view_semesters::vsem_display;
use crate::view_courses::vcrs_display;

use std::{collections::BTreeMap, fmt};
use std::io::{stdin};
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

impl fmt::Display for OfficeHours {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let loc = self.loc.as_deref().unwrap_or("Unknown location");
        write!(f, "{}: {} {} - {}", loc, self.day, 
        self.start.format("%-I:%M%P"),
        self.end.format("%-I:%M%P"),)
    }
}

impl fmt::Display for PhoneNumber {
    // PhoneNumber will be displayed under a specific Professor
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "+{} {} {}", self.country_code, self.area_code, self.local_number)
    }
}

fn parse_time(input: &str) -> Option<NaiveTime> {
    let (h, m) = input.split_once(':')?;
    NaiveTime::from_hms_opt(h.trim().parse().ok()?, m.trim().parse().ok()?, 0)
}

fn prompt_time(msg: &str) -> NaiveTime {
    loop {
        match parse_time(&prompt(msg)) {
            Some(t) => return t,
            None => println!("Enter a valid 24-hour time as HH:MM (e.g. 14:30)."),
        }
    }
}

fn prompt_day() -> Weekday {
    loop {
        println!("Which day?\n[1] Monday\n[2] Tuesday\n[3] Wednesday\n[4] Thursday\n[5] Friday");
        match read_usize() {
            Ok(1) => return Weekday::Mon,
            Ok(2) => return Weekday::Tue,
            Ok(3) => return Weekday::Wed,
            Ok(4) => return Weekday::Thu,
            Ok(5) => return Weekday::Fri,
            Ok(_) => println!("Choose a number from the provided options."),
            Err(_) => println!("Enter a number from the provided options."),
        }
    }
}

fn edit_office_hours(prof: &mut Professor) {
    if prof.office_hours.is_empty() {
        println!("No hours to edit.");  // Allow option to add office hours if there is none
        return;
    }

    println!("Which office hours?");
    for (i, offhr) in prof.office_hours.iter().enumerate() {
        println!("[{}] {}", i + 1, offhr);
    }
    let idx = loop {
        match read_usize() {
            Ok(n) if (1..=prof.office_hours.len()).contains(&n) => break n - 1,
            _ => println!("Enter a number from the provided options."),
        }
    };

    let day = prompt_day();
    let start = prompt_time("Starting at which hour? (HH:MM): ");
    let end = loop {
        let t = prompt_time("Ending at which hour? {HH:MM): ");
        if t > start {break t;}
        println!("End time must be later than start time.");
    };
    let room = prompt("In which room? (leave blank for unknown): ");
    let loc = if room.is_empty() {None} else {Some(room)};

    prof.office_hours[idx] = OfficeHours { day, start, end, loc };
}

fn edit_phone_num(prof: &mut Professor) {
    if prof.phone.is_none() {
        loop {
            match prompt("Would you like to add a phone number?").chars().next() {
                Some(c) => {
                    if matches!(c, 'Y'| 'y'| 'N'| 'n') {
                        if c == 'Y' || c == 'y' {
                            add_phone_number(prof);
                            break;
                        } else {
                            break;
                        }
                    } else {println!("Enter Y or N to add a phone number or exit"); continue;}
                }
                None => {println!("Enter Y or N to add a phone number or exit"); continue;}
            }
        }
    }
    else {  // If there exists a phone number
        
    }
}

fn add_phone_number(prof: &mut Professor) {
    prompt("Enter the new phone number");
}

fn show_professor(prof: &Professor, taught: &[&Course]) {
    println!("----------------------\nProfessor {}\n----------------------", prof.name);
    println!("Email: {}", prof.email);
    println!("Office Hours: ");
    for offhrs in &prof.office_hours {
        println!("   {}", offhrs)
    }
    println!("Rating: {}", prof.rating);
    println!("Courses:");
    if taught.is_empty() {
        println!("   (none)");
    }
    for c in taught {
        println!("   {} - {}", c.code, c.name);
    }
}

fn vprof_display(vp: &mut [Professor], vc: &[&Course]) {
    /* Be able to view and edit Professor info */
    if vp.is_empty() {println!("NO PROFESSORS!"); return;}

    loop {
        println!("PROFESSORS VIEW");
        for (i, p) in vp.iter().enumerate() {
            println!("[{}] {}", i + 1, p.name);
        }
        println!("[{}] Go back", vp.len() + 1);

        let num = match read_usize() {
            Ok(n) => n,
            Err(e) => {println!("Enter a number from the provided options. Error: {}", e); continue;}
        };
        if num == vp.len() + 1 {break;}
        if num == 0 || num > vp.len() {
            println!("Enter a number within the bounds of the provided options.");
            continue;
        }

        // List is shown as 1-based, Professor Vec is 0-based
        let idx = num - 1;
        let prof: &mut Professor = &mut vp[idx];

        // Courses taught by this professor: each course stores its professor's index
        let taught: Vec<&Course> = vc.iter()
            .filter(|c| c.professor == idx)
            .copied().collect();

        loop {
            show_professor(prof, &taught);
            // ADD PHONE NUMBER
            println!("[1] Edit email  [2] Edit office hours  [3] Edit rating\n[4] Go back");
            match read_usize() {
                Ok(1) => {
                    let email = prompt("Enter the new email: ");
                    if email.is_empty() {println!("Email unchanged.");}
                    else {prof.email = email;}
                }
                Ok(2) => edit_office_hours(prof),
                Ok(3) => {
                    match prompt("Enter the new rating (either W - good, N - neutral, or L - bad): 
                        ").chars().next() {
                            Some(c) => {
                                loop {
                                    if matches!(c, 'w' | 'W' | 'n' | 'N' | 'l' | 'L') {
                                        prof.rating = c.to_ascii_uppercase();
                                        break;
                                    } else {  // User submitted an invalid letter
                                        println!("Type in a valid letter.");
                                        continue;
                                    }
                                }
                            },
                            None => println!("Rating unchanged."),
                        }
                }
                Ok(4) => break,
                Ok(_) | Err (_) => println!("Enter a number from the provided options."),
            }
        }
    }
}
