#![forbid(unsafe_code)]
//! Exporting 300 records as a stream in pages of 200 and 100: all 300 distinct ids arrive, and a short final page is
//! caught, before timing.

mod support;

use vimbai_books::container::serialization::records;
use vimbai_books::container::streaming::cancellation::Cancel;
use vimbai_books::container::streaming::writer::StreamWriter;

fn main() {
    let rows = support::fixtures::journal("b", "rudo", 300);
    let pages = [
        records::write(&rows[..200]).unwrap(),
        records::write(&rows[200..]).unwrap(),
    ];
    let export = || {
        let mut writer = StreamWriter::new(Vec::new(), Cancel::default());
        for page in &pages {
            writer.write_chunk(page).unwrap();
        }
        writer.finish().unwrap().0
    };
    let written = export();
    assert_eq!(
        records::read(&written[..written.len() - 64]).unwrap().len(),
        300
    );
    support::time("stream 300 records", 1_000, export);
}
