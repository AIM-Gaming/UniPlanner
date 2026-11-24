use std::{collections::BTreeMap, io::{stdin}, num::ParseIntError};

#[derive(Debug)]
struct Professor {
    name: &'static str
    // email: &'static str
    // phone: max 15-digits, extra characters to make up the str, including '+', '(', ')', and '-'.
    // office_hours: &'static str
}

#[derive(Debug)]
struct Course {
    code: &'static str,
    name: &'static str,
    professor: Professor,
    grade: &'static str,
    completion_status: &'static str
}

#[derive(Debug)]
struct Semester {
    name: &'static str,
    gpa: f64,
    courses: Vec<Course>
}

fn main() {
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

        let jofe = Professor {
            name: "Joseph Ferguson",
        };
        let chaker = Professor {
            name: "Chaker Eid",
        };
        let course = Course {
            code: "MATH169",
            name: "Calculus for Business & Social & Life Sciences",
            professor: jofe,
            grade: "B-",
            completion_status: "Completed",
        };
        let course2 = Course {
            code: "CISB307",
            name: "Database Fundamentals",
            professor: chaker,
            grade: "A",
            completion_status: "In Progress"
        };
        let sem1 = Semester {
            name: "Spring 2026",
            gpa: 3.78,
            courses: vec![course, course2]
        };
        let semesters = vec![sem1];

        let mut user_in = String::new();
        stdin().read_line(&mut user_in).unwrap();
        let choice = user_in.trim().parse::<i32>();

        match choice {
            Ok(k) => {
                if tabs.contains_key(&k) {
                    match tabs[&k] {
                        "View Semesters" => vsem_display(semesters),
                        "Quit" => {println!("Thanks for using my app!"); return;}
                        _ => println!("Opening {} tab", tabs[&k])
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

fn vsem_display(vs: Vec<Semester>) {
    if vs.len() == 0 {println!("NO SEMESTERS"); return;}
    loop {
        for (i, s) in vs.iter().enumerate() {
            println!("{} [{}]\t\t GPA: {}\nCourses ({}):", s.name, i+1, s.gpa, s.courses.len());
            for c in s.courses.iter() {
                println!("  {} - {}\n", c.code, c.name);
            }
        }
        println!("\nGo back [{}]", vs.len() + 1);
        match read_usize() {
            Ok(idx) => {
                /*
                    Index vectors and arrays with 'usize' with no reference. You can copy the number received through user input
                    because it's cheap. You have to BORROW for stuff like HashMaps because a key could be something costly like a long
                    String type, so it opts to simply look at the memory address of the key instead of copying and comparing it.
                */
                if idx <= vs.len() {
                    loop {                    
                        let s = &vs[idx - 1];
                        println!("{}\t\t GPA: {}\nCourses ({}):", s.name, s.gpa, s.courses.len());
                        for (i, c) in s.courses.iter().enumerate() {
                            println!("  [{}] {} - {}\n", i + 1, c.code, c.name);
                        }
                        println!("Go back [{}]", s.courses.len() + 1);
                        
                        match read_usize() {
                            Ok(idx) => {
                                if idx <= s.courses.len() {
                                    loop {
                                        course_view(&s.courses[idx - 1]);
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
                } else if idx == vs.len() + 1 {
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

fn course_view (course: &Course) {
    println!("COURSE INFO\nCode: {}\nName: {}\nProfessor: {}\nGrade: {}\nCompletion Status: {}",
        course.code, course.name, course.professor.name, course.grade, course.completion_status);
}
fn read_usize() -> Result<usize, ParseIntError> {
    let mut ipt = String::new();
    stdin().read_line(&mut ipt).unwrap();
    let input = ipt.trim().parse::<usize>();
    return input;
}

fn vcrs_display(vc: Vec<Course>) {

}