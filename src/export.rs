use buku_bahasa_inggris::{build_book, TocItem};
use serde_json::json;
use std::fs;

fn main() {
    fs::create_dir_all("public/data").expect("Gagal membuat folder public/data");
    let books = build_book();

    let toc: Vec<TocItem> = books
        .iter()
        .map(|c| TocItem {
            id: c.id,
            part: c.part,
            number_label: c.number_label,
            title: c.title,
            subtitle: c.subtitle,
            level: c.level,
            read_minutes: c.read_minutes,
        })
        .collect();

    let toc_json = json!({
        "book_title": "Mastering English: Panduan Lengkap dari Nol hingga Percakapan Nyata",
        "total_chapters": books.len(),
        "chapters": toc
    });
    fs::write("public/data/toc.json", toc_json.to_string()).expect("Gagal menulis toc.json");

    for ch in &books {
        let ch_json = json!({
            "total_chapters": books.len(),
            "chapter": ch
        });
        let path = format!("public/data/chapter-{}.json", ch.id);
        fs::write(path, ch_json.to_string()).expect("Gagal menulis file bab");
    }

    let full_json = serde_json::to_string(&books).expect("Gagal serialize buku");
    fs::write("public/data/books.json", full_json).expect("Gagal menulis books.json");

    println!("Berhasil mengekspor {} bab ke public/data/", books.len());
}
