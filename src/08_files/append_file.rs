use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

fn sample_file_path(file_name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample_files");
    fs::create_dir_all(&folder).expect("Could not create the sample_files folder");
    folder.join(file_name)
}

fn append_line(path: &Path, line: &str) {
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .expect("Could not open the file for appending");

    writeln!(file, "{line}").expect("Could not append the line");
}

fn main() {
    let path = sample_file_path("append_file.txt");

    fs::write(&path, "Shopping list:\n").expect("Could not write the first line");

    let items = ["Milk", "Bread", "Apples"];
    for item in items {
        append_line(&path, item);
        println!("Appended: {item}");
    }

    let content = fs::read_to_string(&path).expect("Could not read the file");
    println!("Final content:");
    print!("{content}");
}
