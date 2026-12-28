use std::fs;
use std::path::{Path, PathBuf};

struct Book {
    title: String,
    author: String,
    pages: u32,
}

impl Book {
    fn new(title: &str, author: &str, pages: u32) -> Book {
        Book {
            title: title.to_string(),
            author: author.to_string(),
            pages,
        }
    }

    fn to_csv_line(&self) -> String {
        format!("{},{},{}", self.title, self.author, self.pages)
    }

    fn from_csv_line(line: &str) -> Option<Book> {
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() != 3 {
            return None;
        }
        let pages = parts[2].trim().parse::<u32>().ok()?;
        Some(Book::new(parts[0], parts[1], pages))
    }
}

fn sample_file_path(file_name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("sample_files");
    fs::create_dir_all(&folder).expect("Could not create the sample_files folder");
    folder.join(file_name)
}

fn write_and_show(path: &Path, text: &str) {
    fs::write(path, text).expect("Could not write the file");
    let content = fs::read_to_string(path).expect("Could not read the file");
    println!("File content: {content}");
}

fn save_books(path: &Path, books: &[Book]) {
    let mut content = String::new();
    for book in books {
        content.push_str(&book.to_csv_line());
        content.push('\n');
    }
    fs::write(path, content).expect("Could not save the books");
}

fn load_books(path: &Path) -> Vec<Book> {
    let content = fs::read_to_string(path).expect("Could not load the books");
    content.lines().filter_map(Book::from_csv_line).collect()
}

fn main() {
    let text_path = sample_file_path("write_file.txt");
    write_and_show(&text_path, "This is the first version.");

    println!("Overwriting the file...");
    write_and_show(&text_path, "This is the second version.");

    let csv_path = sample_file_path("write_file.csv");
    let books = vec![
        Book::new("The Hobbit", "J. R. R. Tolkien", 310),
        Book::new("Dune", "Frank Herbert", 412),
        Book::new("Emma", "Jane Austen", 474),
    ];
    save_books(&csv_path, &books);
    println!("Saved {} books as CSV lines.", books.len());

    for book in load_books(&csv_path) {
        println!("{} by {} ({} pages)", book.title, book.author, book.pages);
    }
}
