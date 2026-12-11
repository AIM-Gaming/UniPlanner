use crate::utils::{Course, Professor, OfficeHours, PhoneNumber, prompt, read_usize};
use chrono::{NaiveTime, Weekday};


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
    loop {
        match &prof.phone {  // If there is an existing phone number
            Some(ph) => {
                println!("Edit the following number:");
                println!("Test: {}", ph);
            }
            None => {
                match prompt("No phone number found.\nWould you like to add a phone number? (Y/N) ").chars().next() {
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
    }
}

fn add_phone_number(prof: &mut Professor) {
    println!("------------------\nADD PHONE NUMBER\n------------------");
    let mut country_code = prompt("Enter the country code (e.g. +1): +");
    country_code.retain(|c| c != '+');
    let area_code = prompt("Enter the area code: ");
    let local_number = prompt("Enter the local number (e.g. 123-4567): ");
    prof.phone = Some(PhoneNumber{country_code, area_code, local_number});
}

fn show_professor(prof: &Professor, taught: &[&Course]) {
    println!("----------------------\nProfessor {}\n----------------------", prof.name);
    println!("Email: {}", prof.email);
    println!("Office Hours: ");
    for offhrs in &prof.office_hours {
        println!("   {}", offhrs)
    }
    let ph = prof.phone.as_ref();
    println!("Phone Number: {}", ph.map_or_else(|| "None".to_string(), |s| s.to_string()));
    println!("Rating: {}", prof.rating);
    println!("Courses:");
    if taught.is_empty() {
        println!("   (none)");
    }
    for c in taught {
        println!("   {} - {}", c.code, c.name);
    }
}

pub fn vprof_display(vp: &mut [Professor], vc: &[&Course]) {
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
            println!("[1] Edit email  [2] Edit office hours  [3] Edit phone number\n[4] Edit rating\n[5] Go back");
            match read_usize() {
                Ok(1) => {
                    let email = prompt("Enter the new email: ");
                    if email.is_empty() {println!("Email unchanged.");}
                    else {prof.email = email;}
                }
                Ok(2) => edit_office_hours(prof),
                Ok(3) => edit_phone_num(prof),
                Ok(4) => {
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
                Ok(5) => break,
                Ok(_) | Err (_) => println!("Enter a number from the provided options."),
            }
        }
    }
}
