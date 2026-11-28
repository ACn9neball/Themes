use std::{
    fs::{self, File},
    io::{BufRead, BufReader},
};

pub fn read_colors() -> Vec<String> {
    let mut color_vec = vec!["*".to_string(); 21];

    let mut config_path = dirs::config_dir().expect("No system config directory found");
    config_path.push("theme");
    fs::create_dir_all(&config_path).unwrap();
    config_path.push("colors.conf");

    let file = File::open(&config_path).unwrap();
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.unwrap();
        let values = separator(&line);

        // Skip empty lines, comments, or lines missing a value
        if values.len() < 2 || values[0].starts_with('#') {
            continue;
        }

        let index = match values[0].as_str() {
            "foreground" => Some(0),
            "background" => Some(1),
            "cursor" => Some(2),
            "selection_foreground" => Some(3),
            "selection_background" => Some(4),
            "color0" => Some(5),
            "color1" => Some(6),
            "color2" => Some(7),
            "color3" => Some(8),
            "color4" => Some(9),
            "color5" => Some(10),
            "color6" => Some(11),
            "color7" => Some(12),
            "color8" => Some(13),
            "color9" => Some(14),
            "color10" => Some(15),
            "color11" => Some(16),
            "color12" => Some(17),
            "color13" => Some(18),
            "color14" => Some(19),
            "color15" => Some(20),
            _ => None,
        };

        if let Some(i) = index {
            color_vec[i] = values[1].clone();
        }
    }

    color_vec
}

fn separator(line: &str) -> Vec<String> {
    line.split_whitespace().map(|s| s.to_string()).collect()
}
