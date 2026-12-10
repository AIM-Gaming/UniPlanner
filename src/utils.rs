use chrono::{NaiveTime, Weekday};
use std::io::{stdin, stdout, Write};
use std::num::ParseIntError;

#[derive(Debug, Clone)]
pub struct Professor {
    pub name: String,
    pub email: String,
    pub phone: Option<PhoneNumber>,
    pub office_hours: Vec<OfficeHours>,
    pub rating: char
}

#[derive(Debug, Clone)]
pub struct OfficeHours {
    pub day: Weekday,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub loc: Option<String>
}

#[derive(Debug, Clone)]
pub struct PhoneNumber {
    pub country_code: String,
    pub area_code: String,
    pub local_number: String
}

#[derive(Debug)]
pub struct Course {
    pub code: &'static str,
    pub name: &'static str,
    pub semester: &'static str,
    pub professor: usize,
    pub grade: &'static str,
    pub completion_status: &'static str
}

#[derive(Debug)]
pub struct Semester<'a> {
    pub name: &'static str,
    pub gpa: f64,
    pub courses: Vec<&'a Course>
}


pub fn prompt(msg: &str) -> String {
    print!("{}", msg);
    stdout().flush().unwrap();
    let mut s = String::new();
    stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

pub fn course_view (course: &Course, profs: &[Professor]) {
    let prof_name = profs.get(course.professor).map_or("Unknown", |p| p.name.as_str());
    println!("COURSE INFO\n___________\nCode: {}\nName: {}\nProfessor: {}\nGrade: {}\nCompletion Status: {}\n___________",
        course.code, course.name, prof_name, course.grade, course.completion_status);
}

pub fn read_usize() -> Result<usize, ParseIntError> {
    let mut ipt = String::new();
    stdin().read_line(&mut ipt).unwrap();
    let input = ipt.trim().parse::<usize>();
    return input;
}
