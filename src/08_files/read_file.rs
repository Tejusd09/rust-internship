use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

fn sample_file_path(file_name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample_files");
    fs::create_dir_all(&folder).expect("Could not create the sample_files folder");
    folder.join(file_name)
}

fn prepare_sample(path: &Path) {
    let content = "Learn ownership\nPractice borrowing\nBuild a small project\n";
    fs::write(path, content).expect("Could not prepare the sample file");
}

fn read_whole_file(path: &Path) -> String {
    fs::read_to_string(path).expect("Could not read the file")
}

fn read_lines(path: &Path) -> Vec<String> {
    let file = File::open(path).expect("Could not open the file");
    let reader = BufReader::new(file);

    let mut lines = Vec::new();
    for line in reader.lines() {
        lines.push(line.expect("Could not read a line"));
    }
    lines
}

fn main() {
    let path = sample_file_path("read_file.txt");
    prepare_sample(&path);

    if !path.exists() {
        println!("Sample file is missing.");
        return;
    }
    println!("Found the sample file.");

    println!("Whole file:");
    print!("{}", read_whole_file(&path));

    println!("Line by line:");
    for (index, line) in read_lines(&path).iter().enumerate() {
        println!("{}. {}", index + 1, line);
    }
}
