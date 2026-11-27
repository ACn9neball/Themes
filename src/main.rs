mod browser;
mod color_parser;

use capitalize::Capitalize;
use chrono::prelude::*;
use clap::{Parser, Subcommand};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::{
    env::current_dir,
    fs::{self, File, canonicalize, write},
    io::{self, BufReader},
    path::{Path, PathBuf},
    process::Command,
};

const APP_NAME: &str = "theme";
const CONFIG_FILE_NAME: &str = "config.json";

#[derive(Debug, Parser)]
#[command(author, version, about, long_about= None)]
struct Interface {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Deserialize, Serialize)]
struct Theme {
    title: String,
    directory: String,
    current: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    #[command(visible_alias = "-r")]
    Random,
    #[command(visible_alias = "-d")]
    Display { name: String },
    #[command(visible_alias = "-l")]
    List,
    #[command(visible_alias = "-a")]
    Add(NewArgs),
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct NewArgs {
    #[arg(short, long)]
    title: String,

    #[arg(short, long)]
    path: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut config_path = dirs::config_dir().ok_or("No system config file")?;
    config_path.push(APP_NAME);
    fs::create_dir_all(&config_path)?;
    config_path.push(CONFIG_FILE_NAME);

    let file = File::open(&config_path)?;
    let reader = BufReader::new(file);
    let mut themes: Vec<Theme> = serde_json::from_reader(reader)?;
    let control = Interface::parse();
    let mut update = false;
    let exclusion: &[usize] = &[15];

    match &control.command {
        Commands::Random => {
            let current_date: DateTime<Local> = Local::now();
            let date = current_date.format("%m/%d").to_string();
            if date == String::from("12/25") {
                let theme = &themes[0];
                apply_wallpaper_theme(&theme.directory).unwrap();
                apply_theme().unwrap();
                for i in 0..themes.len() {
                    if i != 15 {
                        themes[i].current = false;
                    } else {
                        themes[i].current = true;
                    }
                }
            } else if date == String::from("1/1") {
                let theme = &themes[1];
                apply_wallpaper_theme(&theme.directory).unwrap();
                apply_theme().unwrap();
                for i in 0..themes.len() {
                    if i != 16 {
                        themes[i].current = false;
                    } else {
                        themes[i].current = true;
                    }
                }
            } else {
                let mut random = random_fn(themes.len(), exclusion);
                while random == 1 || random == 0 {
                    random = random_fn(themes.len(), exclusion);
                }
                let theme = &themes[random];
                apply_wallpaper_theme(&theme.directory).unwrap();
                apply_theme().unwrap();
                for i in 0..themes.len() {
                    if i != random {
                        themes[i].current = false;
                    } else {
                        themes[i].current = true;
                    }
                }
            }
            update = true;
        }

        Commands::Display { name } => {
            let mut found = false;
            for theme in themes.iter_mut() {
                if theme.title == name.to_lowercase() {
                    theme.current = true;
                    apply_wallpaper_theme(&theme.directory).unwrap();
                    apply_theme().unwrap();
                    found = true;
                    update = true;
                } else {
                    theme.current = false;
                }
            }

            if !found {
                println!("Theme does not exist");
            }
        }
        Commands::List => {
            let mut count = 0;
            let mut current: Option<&str> = None;
            for theme in &themes {
                println!("- {}", theme.title.capitalize());
                count = count + 1;
                if theme.current {
                    current = Some(&theme.title);
                }
            }

            println!("\nThemes: {}", count);
            if let Some(value) = current {
                println!("Current Theme: {}", value.capitalize());
            }
        }
        Commands::Add(arg) => {
            let title = arg.title.to_lowercase();
            let expand_path = shellexpand::tilde(&arg.path).to_string();
            let directory = match canonicalize(&expand_path) {
                Ok(p) => p.to_string_lossy().into_owned(),
                Err(_) => {
                    if Path::new(&expand_path).is_absolute() {
                        expand_path
                    } else {
                        let mut current_dir = current_dir()?;
                        current_dir.push(&expand_path);
                        current_dir.to_string_lossy().into_owned()
                    }
                }
            };
            let theme: Theme = Theme {
                title: title,
                directory: directory,
                current: false,
            };
            themes.push(theme);
            update = true;
            println!("Added!");
        }
    }

    if update {
        let updated = File::create(&config_path)?;
        serde_json::to_writer_pretty(updated, &themes)?;
        update_files();
    }

    Ok(())
}

fn run_cmd(program: &str, args: &[&str]) -> io::Result<()> {
    let status = Command::new(program).args(args).status()?;
    if !status.success() {
        eprintln!("{program} exited with status: {status}");
    }
    Ok(())
}

fn apply_wallpaper_theme(theme: &str) -> io::Result<()> {
    // 1. Set wallpaper with swww
    run_cmd(
        "swww",
        &[
            "img",
            "-t",
            "wipe",
            "--transition-angle",
            "90",
            "--transition-duration",
            "5",
            theme,
        ],
    )?;

    // 2. Generate colors with wallust (or swap this out for your wallust crate function)
    run_cmd("wallust", &["run", theme])?;

    // 3. Generate pywal cache without setting wallpaper (-n)
    run_cmd("wal", &["-i", theme, "-n"])?;

    Ok(())
}

fn random_fn(tthemes: usize, theme: &[usize]) -> usize {
    loop {
        let random = rand::thread_rng().gen_range(0..tthemes);
        if !theme.contains(&random) {
            return random;
        }
    }
}

fn update_files() {
    update_browser();
    update_zen_theme().unwrap();
}

fn update_browser() {
    let contents = browser::main();
    let file_name = "userChrome.css";
    let mut config_path = dirs::config_dir().ok_or("No system config file").unwrap();
    config_path.push(APP_NAME);
    fs::create_dir_all(&config_path).unwrap();
    config_path.push(file_name);
    write(config_path, contents).unwrap();
}

fn update_zen_theme() -> io::Result<()> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/n9neball".to_string());
    let home_path = PathBuf::from(home);

    let browser_new = home_path.join(".config/theme/userChrome.css");
    let browser_old = PathBuf::from("/opt/zen-browser-bin/chrome/userChrome.css");

    // Overwrite userChrome.css (note: /opt usually requires root or custom folder permissions)
    fs::copy(&browser_new, &browser_old)?;

    // Equivalent to: rm -rf ~/.cache/zen/*/startupCache/
    let zen_cache = home_path.join(".cache/zen");
    if zen_cache.exists() {
        for entry in fs::read_dir(zen_cache)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let startup_cache = entry.path().join("startupCache");
                if startup_cache.exists() {
                    fs::remove_dir_all(startup_cache)?;
                }
            }
        }
    }

    Ok(())
}

fn apply_theme() -> std::io::Result<()> {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/n9neball".to_string());
    let config = PathBuf::from(home).join(".config");

    let copies = [
        ("theme/theme.css", "waybar/theme.css"),
        ("theme/colors.conf", "kitty/colors.conf"),
        ("theme/hypr-colors.conf", "hypr/colors.conf"),
        ("theme/colors-rofi.rasi", "rofi/colors-rofi.rasi"),
        (
            "theme/colors-rofi.rasi",
            "rofi/wifi/themes/colors-rofi.rasi",
        ),
    ];

    for (src, dst) in copies {
        let src_path = config.join(src);
        let dst_path = config.join(dst);

        if let Some(parent) = dst_path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::copy(&src_path, &dst_path)?;
    }

    // Reload waybar without invoking bash
    let _ = Command::new("pkill").args(["-SIGUSR2", "waybar"]).status();

    Ok(())
}
