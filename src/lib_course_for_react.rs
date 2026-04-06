use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;

#[derive(Serialize, Deserialize)]
pub struct CourseSection {
    #[serde(flatten)]
    pub section_titles: BTreeMap<String, String>,
    pub lessons: Vec<Lesson>,
}

#[derive(Serialize, Deserialize)]
pub struct Lesson {
    #[serde(flatten)]
    pub lesson_titles: BTreeMap<String, String>,
    pub transcript: String
}

pub fn read_json_file() -> Result<Vec<CourseSection>, Box<dyn std::error::Error>> {
    let file_path = "react_courses.json";
    let data = fs::read_to_string(file_path)?;    

    let courses: Vec<CourseSection> = serde_json::from_str(&data)?;
    Ok(courses)
}

pub fn get_lesson_by_index(index_section: usize, index_lesson: usize) 
    -> Result<String, Box<dyn std::error::Error>> 
{
    let sections: Vec<CourseSection> = read_json_file()?;

    let mut content: String = String::new();

    let section_titles = &sections[index_section].section_titles;
    for (key, value) in section_titles {
        content.push_str(&format!("{}: {}\n", key, value));
    }
    let lesson_titles = &sections[index_section].lessons[index_lesson].lesson_titles;
    for (key, value) in lesson_titles {
        content.push_str(&format!("{}: {}\n", key, value));
    }
    let transcript = &sections[index_section].lessons[index_lesson].transcript;
    content.push_str(&format!("Transcript: {}", transcript));
    Ok(content)
}