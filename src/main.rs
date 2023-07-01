use std::io;
use std::fs;
use std::env;
use std::process;
use regex::Regex;
use std::fs::File;
use std::io::Write;
use walkdir::WalkDir;
use ansi_term::Colour;
use threadpool::ThreadPool;
use std::sync::{Arc, Mutex};
use std::io::{BufRead, BufReader};
use clap::{arg, command, value_parser, ArgAction};

pub type Match = (usize, usize);

pub trait Pattern {
    fn find(&self, haystack: &str) -> Vec<Match>;
}


impl Pattern for String {

    fn find(&self, haystack: &str) -> Vec<Match> {
        haystack
            .match_indices(self)
            .map(|(start, text)| (start, start + text.len()))
            .collect()
    }

}


impl Pattern for Regex {

    fn find(&self, haystack: &str) -> Vec<Match> {
        self.find_iter(haystack)
            .map(|m| (m.start(), m.end()))
            .collect()
    }

}


fn main() {

    let matches = command!()
        .arg(arg!([PATTERN] "Match pattern").required(true))
        .arg(arg!([PATH] "File or DIR path"))
        .arg(arg!(
                -i --invert ... "Turn invert match on"
            )
            .action(ArgAction::SetTrue)
        )
        .arg(arg!(
                -o --onlynames ... "Only search in file and directory names"
            )
            .action(ArgAction::SetTrue)
        )
        .arg(arg!(
                -n --lines ... "Display matched lines number"
            )
            .action(ArgAction::SetTrue)
        )
        .arg(arg!(
            -r --regex ... "Enable regex mode"
        )
        .action(ArgAction::SetTrue)
        )
        .arg(arg!(
                -t --threads <usize> ... "Number of threads"
            )
            .required(false)
            .value_parser(value_parser!(usize)),
        )
        .arg(arg!(
            -d --depth <usize> ... "Depth of search directory"
        )
        .required(false)
        .value_parser(value_parser!(usize)),
        )
    .get_matches();

    let mut invert = false;
    let mut linse = false;
    let mut is_reg = false;
    let mut path: String = "/".to_string();
    let mut pattern: String = "".to_string();
    let mut threads_num: usize = 4;
    let mut depth: usize = 4;
    let mut only_names = false;
    let is_file: bool;

    if let Ok(current_dir) = env::current_dir() {
        if let Some(dir_str) = current_dir.to_str() {
            path = dir_str.to_owned();
        }
    }

    if matches.get_flag("invert") {
        invert = true;
    }

    if matches.get_flag("lines") {
        linse = true;
    }

    if matches.get_flag("regex") {
        is_reg = true;
    }

    if matches.get_flag("onlynames") {
        only_names = true;
    }

    if let Some(input_path) = matches.get_one::<String>("PATH") {
        path = input_path.to_string();
    }

    if let Some(input_pattern) = matches.get_one::<String>("PATTERN") {
        pattern = input_pattern.to_string();
    }

    if let Some(threads) = matches.get_one::<usize>("threads") {
        threads_num = *threads;
    }

    if let Some(input_depth) = matches.get_one::<usize>("depth") {
        depth = *input_depth;
    }

    let metadata = fs::metadata(path.to_owned()).expect("Failed to get metadata");

    if metadata.is_dir() {
        is_file = false;
    } else if metadata.is_file() {
        is_file = true;
    } else {
        println!("{}", Colour::Red.paint("You input a wrong path!"));
        process::exit(0);
    }

    if only_names & is_file {
        println!("\x1b[31mpath you have specified belongs to a file. You cannot simultaneously enter the --onlynames flag!\x1b[0m");
        process::exit(0);
    }

    if only_names {
        search_in_names(path, pattern, depth, invert, is_reg)
    } else {
        search_in_contents(path, pattern, threads_num, depth, invert, linse, is_file, is_reg);
    }

}


fn search_in_names(path: String, pattern_str: String, depth: usize, invert: bool, is_reg: bool) {

    let pattern_re = Regex::new(&pattern_str).unwrap();
    let pattern_re_s = String::from(pattern_str);

    let pattern: &dyn Pattern;
    if is_reg {
        pattern = &pattern_re;
    } else {
        pattern = &pattern_re_s;
    }

    for entry in WalkDir::new(path).max_depth(depth).into_iter().filter_map(|entry| entry.ok()) {
        if entry.file_type().is_file() |  entry.file_type().is_dir() {
            let path_string = entry.path().display().to_string();
            let matches = pattern.find(&path_string);
            let match_len = matches.len();
            let mut output = String::with_capacity(path_string.len());
            let mut last_end = 0;
            for (start, end) in matches {
                output.push_str(unsafe { path_string.get_unchecked(last_end..start) });
                push_coloured(&mut output, unsafe { path_string.get_unchecked(start..end) });
                last_end = end;
            }
            output.push_str(unsafe { path_string.get_unchecked(last_end..path_string.len()) });

            if !invert & (match_len > 0) {
                println!("{}", output);
            } else if invert & (match_len == 0) {
                println!("{}", output);
            }
        }
    }



}


fn search_in_contents(path: String, pattern_str: String, threads_num: usize, depth: usize, invert: bool, linse: bool, is_file: bool, is_reg: bool) {
    let pool = ThreadPool::new(threads_num);

    let mut file_paths: Vec<String> = Vec::new();

    if is_file {
        file_paths.push(path);
    } else {
        for entry in WalkDir::new(path).max_depth(depth).into_iter().filter_map(|entry| entry.ok()) {
            if entry.file_type().is_file() {
                let path_string = entry.path().display().to_string();
                file_paths.push(path_string);
            }
        }
    }

    let shared_pattern: Arc<dyn Pattern + Send + Sync> = if is_reg {
        let pattern_re = Regex::new(&pattern_str).unwrap();
        Arc::new(pattern_re)
    } else {
        let pattern_re = String::from(pattern_str);
        Arc::new(pattern_re)
    };

    let stdout = io::stdout();
    let stdout = Arc::new(Mutex::new(stdout));

    for file_path in file_paths.to_owned().iter() {
        let shared_pattern = Arc::clone(&shared_pattern);
        let locked_stdout = Arc::clone(&stdout);
        let curr_file_path = file_path.clone();
        pool.execute(move|| {
            let mut result: Vec<String> = Vec::new();
            let mut invert_result: Vec<String> = Vec::new();
            let file = File::open(curr_file_path.clone()).expect("Failed to open file");
            let reader = BufReader::new(file);
            for (line_number, line) in reader.lines().enumerate() {
                let line = line.expect("Failed to read line");
                let matches = shared_pattern.find(&line);
                let mut output = String::with_capacity(line.len());
                let mut last_end = 0;
                let match_len = matches.len();
                for (start, end) in matches {
                    output.push_str(unsafe { line.get_unchecked(last_end..start) });
                    push_coloured(&mut output, unsafe { line.get_unchecked(start..end) });
                    last_end = end;
                }
                output.push_str(unsafe { line.get_unchecked(last_end..line.len()) });
                let mut output_str = format!("{}", output);
                if linse {
                    output_str = format!("\x1b[32m{}:\x1b[0m {}", line_number+1, output);
                }
                if match_len > 0 {
                    result.push(output_str);
                } else {
                    invert_result.push(output_str);
                }
            }

            if !invert & (result.len() > 0) {
                let mut locked_stdout = locked_stdout.lock().unwrap();
                _ = writeln!(locked_stdout, "matches in \x1b[33m{}:\x1b[0m", curr_file_path);
                for res in result.iter() {
                    _ = writeln!(locked_stdout, "\t{}", res);
                }
            } else if invert & (invert_result.len() > 0) {
                let mut locked_stdout = locked_stdout.lock().unwrap();
                _ = writeln!(locked_stdout, "matches in \x1b[32m{}:\x1b[0m", curr_file_path);
                for res in invert_result.iter() {
                    _ = writeln!(locked_stdout, "\t{}", res);
                }
            }
        });
    }
    pool.join();
}


fn push_coloured(dest: &mut String, src: &str) {
    dest.push_str("\x1b[96m");
    dest.push_str(src);
    dest.push_str("\x1b[0m");
}
