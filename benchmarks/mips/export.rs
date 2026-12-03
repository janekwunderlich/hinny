// Export the same generator and f32 arithmetic used by the native vector benchmark.
#[path = "../../crates/hinny/examples/support/clustered.rs"]
mod clustered;

use std::{env, fs::File, io::{BufWriter, Write}, path::PathBuf};

fn main() -> std::io::Result<()> {
    let dir = PathBuf::from(env::args().nth(1).expect("output directory"));
    let spread: f32 = env::args().nth(2).expect("spread").parse().unwrap();
    // The first rows are the same however many there are.
    let rows: usize = env::args().nth(3).expect("rows").parse().unwrap();
    let (mut values, topics) = clustered::synthetic(rows, 256);
    clustered::spread_lengths(&mut values, 256, spread, &topics);
    let mut data = BufWriter::new(File::create(dir.join("vectors.f32"))?);
    for x in values { data.write_all(&x.to_le_bytes())?; }
    let mut labels = BufWriter::new(File::create(dir.join("topics.u32"))?);
    for x in topics { labels.write_all(&(x as u32).to_le_bytes())?; }
    data.flush()?;
    labels.flush()
}
