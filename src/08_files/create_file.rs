use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

fn sample_file_path(file_name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample_files");
    fs::create_dir_all(&folder).expect("Could not create the sample_files folder");
    folder.join(file_name)
}

fn report_existence(path: &Path) {
    if path.exists() {
        println!("The file exists: {}", path.display());
    } else {
        println!("The file does not exist: {}", path.display());
    }
}

fn main() {
    let path = sample_file_path("create_file.txt");

    if path.exists() {
        fs::remove_file(&path).expect("Could not remove the old file");
    }
    report_existence(&path);

    let mut file = File::create(&path).expect("Could not create the file");
    writeln!(file, "Hello from Rust!").expect("Could not write to the file");
    println!("Created the file and wrote a greeting.");

    report_existence(&path);

    let missing_path = sample_file_path("create_file_missing.txt");
    report_existence(&missing_path);
}
