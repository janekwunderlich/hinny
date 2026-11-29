//! Data written by earlier versions still reads: each directory in tests/fixtures was written by
//! `examples/make_fixture.rs` at that version, and must stay readable (and writable on top of)
//! by this one. A version that drops one changes what it promises (DESIGN.md, "Formats").

use std::path::{Path, PathBuf};

use hinny::index::{Doc, Index, Op};
use hinny::{Database, Document, Metric, Schema, Value};

fn vector(k: u64) -> Vec<f32> {
    (0..8).map(|i| (((k * 7 + i * 13) % 17) as f32 - 8.0) / 8.0).collect()
}

fn schema() -> Schema {
    Schema::new().text("title", 2.0).text("body", 1.0).int("year").string("kind").vector(8)
}

/// A copy, so tests never change the committed files.
fn copy(fixture: &str, name: &str) -> PathBuf {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(fixture);
    let to = std::env::temp_dir().join(format!("hinny-format-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&to);
    fn walk(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap().flatten() {
            if e.file_type().unwrap().is_dir() {
                walk(&e.path(), &to.join(e.file_name()));
            } else {
                std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
            }
        }
    }
    walk(&from, &to);
    to
}

fn live(k: u64) -> bool {
    k < 110 && !(k < 100 && k % 7 == 0) && k != 101
}

fn check(dir: &Path, label: &str, extra: &[u64]) {
    check_as(dir, label, extra, schema());
}

fn check_as(dir: &Path, label: &str, extra: &[u64], schema: Schema) {
    let db = Database::open(dir).unwrap();
    let ns = db.namespace("docs", schema).unwrap();
    let want: Vec<u64> = (0..110).filter(|&k| live(k)).chain(extra.iter().copied()).collect();
    let mut have: Vec<u64> = ns.versions().into_keys().collect();
    have.sort_unstable();
    assert_eq!(have, want, "{label}: documents");
    assert_eq!(ns.versions()[&43], 44, "{label}: versions");
    // Full text, from segments and from the log.
    let mut word3: Vec<u64> = ns.query().text("word3").limit(100).run().unwrap().iter().map(|h| h.key).collect();
    word3.sort_unstable();
    assert_eq!(word3, want.iter().copied().filter(|k| k % 5 == 3 || extra.contains(k)).collect::<Vec<_>>(), "{label}: text");
    // Attributes, filters and stored text.
    let h = ns.query().text("document 52").limit(1).run().unwrap().remove(0);
    assert_eq!(h.key, 52, "{label}");
    assert_eq!(h.attr("year"), Some(&Value::Int(2052)), "{label}: attributes");
    assert_eq!(h.attr("kind"), Some(&Value::Str("even".into())), "{label}");
    assert_eq!(h.text("title"), Some("Title 52"), "{label}: stored text");
    let (_, s) = h.snippet.as_ref().expect("a snippet");
    assert!(s.highlights.iter().any(|r| &s.text[r.clone()] == "52"), "{label}: snippet {s:?}");
    let odd = ns.query().filter(hinny::attr("kind").eq("odd")).limit(200).run().unwrap();
    assert_eq!(odd.len(), want.iter().filter(|k| *k % 2 == 1 && !extra.contains(k)).count(), "{label}: filter");
    // Every kind of condition: on columns as that version wrote them, in the log, and (after a
    // merge) as this version writes them.
    let keys = |f: hinny::Filter| {
        let mut k: Vec<u64> = ns.query().filter(f).limit(500).run().unwrap().iter().map(|h| h.key).collect();
        k.sort_unstable();
        k
    };
    let pick = |p: &dyn Fn(u64) -> bool| want.iter().copied().filter(|&k| p(k)).collect::<Vec<_>>();
    let kind = |k: u64| if extra.contains(&k) { "" } else if k % 2 == 0 { "even" } else { "odd" };
    assert_eq!(keys(hinny::attr("year").between(2010, 2049)), pick(&|k| (10..=49).contains(&k)), "{label}: between");
    assert_eq!(keys(hinny::attr("year").one_of([2003i64, 2052, 2500, 1999])), pick(&|k| [3, 52, 500].contains(&k)), "{label}: one of");
    assert_eq!(keys(hinny::attr("year").gt(2104)), pick(&|k| k > 104), "{label}: above");
    assert_eq!(keys(hinny::attr("year").lt(2002)), pick(&|k| k < 2), "{label}: below");
    assert_eq!(keys(hinny::attr("year").exists()), want, "{label}: has a year");
    assert_eq!(keys(hinny::attr("kind").exists()), pick(&|k| !kind(k).is_empty()), "{label}: has a kind");
    assert_eq!(keys(hinny::attr("kind").prefix("EV")), pick(&|k| kind(k) == "even"), "{label}: prefix");
    assert_eq!(keys(hinny::attr("kind").contains("d")), pick(&|k| kind(k) == "odd"), "{label}: contains");
    assert_eq!(keys(hinny::attr("kind").one_of(["odd", "even", "neither"])), pick(&|k| !kind(k).is_empty()), "{label}: one of the kinds");
    assert_eq!(keys(hinny::attr("kind").ne("odd")), pick(&|k| kind(k) != "odd"), "{label}: not");
    assert_eq!(keys(hinny::attr("kind").eq("even") & hinny::attr("year").between(2040, 2060)), pick(&|k| kind(k) == "even" && (40..=60).contains(&k)), "{label}: both");
    // Vectors (vector(k) repeats every 17 keys).
    for k in [3u64, 55, 104] {
        let top = &ns.query().vector(vector(k)).limit(1).run().unwrap()[0];
        assert!((top.score - 1.0).abs() < 1e-4 && top.key % 17 == k % 17, "{label}: vector {k} → {}", top.key);
    }
}

#[test]
fn reads_v0_1() {
    let dir = copy("v0.1", "read");
    check(&dir, "as written by 0.1", &[]);
    // A read-only snapshot needs no write access and changes nothing.
    let before: Vec<_> = std::fs::read_dir(dir.join("docs")).unwrap().flatten().map(|e| (e.file_name(), e.metadata().unwrap().len())).collect();
    let r = Index::open_read_only(&dir.join("docs"), 2).unwrap();
    assert_eq!(r.versions().len(), 94);
    drop(r);
    let after: Vec<_> = std::fs::read_dir(dir.join("docs")).unwrap().flatten().map(|e| (e.file_name(), e.metadata().unwrap().len())).collect();
    assert_eq!(before.len(), after.len());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn reads_v0_2() {
    let dir = copy("v0.2", "read2");
    check(&dir, "as written by 0.2", &[]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn reads_v0_3() {
    let dir = copy("v0.3", "read3");
    check(&dir, "as written by 0.3", &[]);
    // Analyzers, a sparse field, and batches, the last ones only in the log.
    let db = Database::open(&dir).unwrap();
    let more = db.namespace("more", Schema::new().text_with("body", 1.0, hinny::Analyzer::english()).sparse("terms")).unwrap();
    let mut keys: Vec<u64> = more.versions().into_keys().collect();
    keys.sort_unstable();
    assert_eq!(keys, (0..21).filter(|k| *k != 4 && *k != 5).collect::<Vec<_>>());
    assert_eq!(more.query().text("run report").limit(30).run().unwrap().len(), 19, "stemmed");
    let t2: Vec<u64> = more.query().sparse("terms", [("t2", 1.0)]).limit(30).run().unwrap().iter().map(|h| h.key).collect();
    assert_eq!(t2, vec![20, 17, 14, 11, 8, 2], "by weight");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn reads_v0_4() {
    let dir = copy("v0.4", "read4");
    check(&dir, "as written by 0.4", &[]);
    let db = Database::open(&dir).unwrap();
    let more = db.namespace("more", Schema::new().text_with("body", 1.0, hinny::Analyzer::english()).sparse("terms")).unwrap();
    assert_eq!(more.query().text("run report").limit(30).run().unwrap().len(), 19, "stemmed");
    // 0.4: named vector fields with mixed metrics (Schema v6, Format 9, Segment v10, WAL tag 2).
    let multi = db
        .namespace(
            "multi",
            Schema::new()
                .text("body", 1.0)
                .vector(4)
                .vector_named_with("title", 4, hinny::Metric::Dot)
                .vector_named_with("image", 4, hinny::Metric::Euclidean),
        )
        .unwrap();
    let mut keys: Vec<u64> = multi.versions().into_keys().collect();
    keys.sort_unstable();
    assert_eq!(keys, (0..20).filter(|k| *k != 3 && *k != 16).collect::<Vec<_>>());
    // Dot-product named field ranks the largest title vector (key 19, still in WAL) first.
    let top_title = &multi.query().vector_named("title", vec![1.0, 0.0, 0.0, 0.0]).limit(1).run().unwrap()[0];
    assert_eq!(top_title.key, 19);
    // Euclidean named field finds the exact match in segment (key 4) and omits partial doc 2.
    let top_image = &multi.query().vector_named("image", vec![0.0, 1.0, 1.0, 0.0]).limit(1).run().unwrap()[0];
    assert_eq!(top_image.key, 4);
    assert!(multi.document(2).unwrap().vector_named("image").is_none());
    assert!(multi.document(19).unwrap().vector_named("image").is_some());
    // Multi-vector fused query across segment and WAL.
    let fused = multi.query().vector(vec![1.0, 0.0, 0.5, 1.0]).vector_named("title", vec![1.0, 0.0, 0.0, 0.0]).limit(5).run().unwrap();
    assert_eq!(fused.len(), 5);
    assert_eq!(fused[0].vector_scores.len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn writes_on_top_of_v0_1() {
    let dir = copy("v0.1", "write");
    {
        let db = Database::open(&dir).unwrap();
        let ns = db.namespace("docs", schema()).unwrap();
        ns.upsert(Document::new(500).text("title", "New").text("body", "written by this version word3").int("year", 2500).vector(vector(500))).unwrap();
        // Old and new segments merged together.
        ns.optimize().unwrap();
        assert_eq!(ns.stats().segments, 1);
    }
    let db = Database::open(&dir).unwrap();
    let ns = db.namespace("docs", schema()).unwrap();
    assert_eq!(ns.versions().len(), 95);
    assert_eq!(ns.query().text("written").run().unwrap()[0].text("title"), Some("New"));
    drop(ns);
    // Everything else as before.
    std::fs::remove_dir_all(dir.join("docs").join("lock")).ok();
    check(&dir, "after writing", &[500]);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn refuses_newer_formats() {
    let dir = copy("v0.1", "newer");
    let docs = dir.join("docs");
    std::fs::write(docs.join("manifest"), "fugudb-index 99\nnext 5\nsegment 3\nsegment 4\n").unwrap();
    for e in [Index::open(&docs, 2).err().unwrap(), Index::open_read_only(&docs, 2).err().unwrap()] {
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
        assert!(e.to_string().contains("format 99, written by a newer hinny"), "{e}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn upgrading_keeps_older_deletion_files_and_seals_the_manifest() {
    // 0.3 wrote raw deletion bitmaps and an unchecked manifest. Writing on top seals the manifest
    // and writes new deletions with checksums; the untouched raw files must keep reading.
    let dir = copy("v0.3", "upgrade4");
    let docs = dir.join("docs");
    let raw: Vec<_> = std::fs::read_dir(&docs).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "del")).collect();
    let db = Database::open(&dir).unwrap();
    let ns = db.namespace("docs", schema()).unwrap();
    let before = ns.versions().len();
    let gone = *ns.versions().keys().next().unwrap();
    ns.delete(gone).unwrap();
    ns.flush().unwrap();
    drop(ns);
    let manifest = std::fs::read_to_string(docs.join("manifest")).unwrap();
    assert!(manifest.starts_with("fugudb-index 7\n") && manifest.lines().last().unwrap().starts_with("crc32 "), "{manifest}");
    let sealed = std::fs::read_dir(&docs).unwrap().flatten().filter(|e| std::fs::read(e.path()).is_ok_and(|b| b.starts_with(b"fugu-del"))).count();
    assert!(sealed >= 1, "the new deletion is written with a checksum");
    let still_raw = raw.iter().filter(|p| std::fs::read(p).is_ok_and(|b| !b.starts_with(b"fugu-del"))).count();
    std::fs::remove_dir_all(docs.join("lock")).ok();
    let ns = Database::open(&dir).unwrap().namespace("docs", schema()).unwrap();
    assert_eq!(ns.versions().len(), before - 1);
    assert!(ns.get(gone).is_none());
    assert!(still_raw >= 1, "an untouched raw deletion file must have been read beside the sealed ones");
    drop(ns);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// 5,000 clustered vectors as 0.3 wrote them (segment format 7: the codes one after another and
/// the rows in document order, which a search lays out in memory the first time): searched as
/// they are, reported as written before there were checksums, and rewritten by a merge the way
/// this version stores them, with the same answers.
#[test]
fn searches_clustered_vectors_written_by_0_3() {
    // The fixture's vectors: 40 topics, and every 760th document the same vector again.
    let clustered = |k: u64| -> Vec<f32> {
        let t = k % 40;
        (0..16u64).map(|i| (((t * 31 + i * 17) % 23) as f32 - 11.0) / 11.0 + (((k * 7 + i * 13) % 19) as f32 - 9.0) / 60.0).collect()
    };
    let dir = copy("v0.3-vectors", "vectors3");
    let db = Database::open(&dir).unwrap();
    let ns = db.namespace("vecs", Schema::new().int("n").vector(16)).unwrap();
    assert_eq!(ns.versions().len(), 4998, "two deleted");
    let probes: Vec<u64> = (0..5000).step_by(97).collect();
    let nearest = || -> Vec<Vec<u64>> { probes.iter().map(|&k| ns.query().vector(clustered(k)).limit(5).run().unwrap().iter().map(|h| h.key).collect()).collect() };
    let before = nearest();
    // What it finds is as near as the five nearest of every live document, compared one by one.
    let unit = |k: u64| -> Vec<f32> {
        let v = clustered(k);
        let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        v.iter().map(|x| x / n).collect()
    };
    let dist = |a: &[f32], k: u64| -> f32 { a.iter().zip(unit(k)).map(|(x, y)| (x - y) * (x - y)).sum() };
    for (&k, hits) in probes.iter().zip(&before) {
        let q = unit(k);
        let mut all: Vec<f32> = (0..5000).filter(|d| *d != 7 && *d != 4999).map(|d| dist(&q, d)).collect();
        all.sort_by(f32::total_cmp);
        let found: Vec<f32> = hits.iter().map(|&h| dist(&q, h)).collect();
        assert_eq!(hits.len(), 5);
        assert!(found.iter().zip(&all).all(|(f, a)| (f - a).abs() < 1e-4) && !hits.contains(&7) && !hits.contains(&4999), "{k}: {hits:?} at {found:?}, the nearest at {:?}", &all[..5]);
    }
    let s = ns.stats();
    assert!(s.vector_caches == 1 && s.vector_cache_bytes > 5000, "a format 7 segment is laid out in memory: {s:?}");
    let v = ns.verify().unwrap();
    assert_eq!((v.segments, v.unchecked_segments), (0, 1));
    // Rewritten: stored as a search reads it, with checksums.
    ns.optimize().unwrap();
    assert_eq!(nearest(), before);
    let s = ns.stats();
    assert_eq!((s.segments, s.vector_caches, s.vector_cache_bytes), (1, 0, 0));
    let v = ns.verify().unwrap();
    assert_eq!((v.segments, v.unchecked_segments), (1, 0));
    drop(ns);
    drop(db);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The version a file says it is: a segment's (bytes 4–8), a log's (8–12).
fn file_version(path: &Path, at: usize) -> u32 {
    u32::from_le_bytes(std::fs::read(path).unwrap()[at..at + 4].try_into().unwrap())
}

fn named_files(dir: &Path, ending: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.file_name().unwrap().to_string_lossy().ends_with(ending)).collect();
    out.sort();
    out
}

fn segment_versions(dir: &Path) -> Vec<u32> {
    named_files(dir, ".swt").iter().map(|p| file_version(p, 4)).collect()
}

/// The logs, oldest first, by number.
fn logs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<(u64, PathBuf)> = std::fs::read_dir(dir).unwrap().flatten().filter_map(|e| e.file_name().to_string_lossy().strip_prefix("wal-").and_then(|n| n.parse().ok()).map(|n| (n, e.path()))).collect();
    out.sort();
    out.into_iter().map(|(_, p)| p).collect()
}

fn head(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap().lines().next().unwrap().to_string()
}

/// A namespace written by 0.3 takes a named vector field: its old segments and the new ones,
/// with and without the new field's vectors, read and merge, and it reads as before.
#[test]
fn a_v0_3_namespace_takes_a_named_vector() {
    let dir = copy("v0.3", "named");
    let docs = dir.join("docs");
    let more = || schema().vector_named_with("image", 4, Metric::Dot);
    let image = |k: u64| vec![1.0 + k as f32 / 100.0, 0.5, -0.25, (k % 3) as f32];
    {
        let db = Database::open(&dir).unwrap();
        let ns = db.namespace("docs", more()).unwrap();
        assert_eq!(head(&docs.join("manifest")), "fugudb-index 9", "two vector fields");
        assert_eq!(file_version(logs(&docs).last().unwrap(), 8), 9, "a log of their format");
        ns.upsert(Document::new(500).text("title", "New").text("body", "written by this version word3").int("year", 2500).vector(vector(500)).vector_named("image", image(500))).unwrap();
        ns.upsert(Document::new(501).text("title", "Pictured").text("body", "only an image word3").int("year", 2501).vector_named("image", image(501))).unwrap();
        ns.flush().unwrap();
        assert_eq!(*segment_versions(&docs).last().unwrap(), 10);
        assert_eq!(ns.query().vector_named("image", image(501)).limit(1).run().unwrap()[0].key, 501);
        // Old and new segments merged together.
        ns.optimize().unwrap();
        assert_eq!((ns.stats().segments, segment_versions(&docs)), (1, vec![10]));
        let v = ns.verify().unwrap();
        assert_eq!((v.segments, v.unchecked_segments), (1, 0));
    }
    let schema_file = std::fs::read_to_string(docs.join("schema")).unwrap();
    assert!(schema_file.starts_with("fugudb schema 6\n") && schema_file.contains("\nvector 8\nvectorfield 4 dot image\n"), "{schema_file}");
    // A schema without the new field no longer opens it.
    assert_eq!(Database::open(&dir).unwrap().namespace("docs", schema()).err().unwrap().kind(), std::io::ErrorKind::InvalidInput);
    {
        let db = Database::open(&dir).unwrap();
        let ns = db.namespace("docs", more()).unwrap();
        let hits = ns.query().vector_named("image", image(500)).limit(2).run().unwrap();
        assert_eq!(hits.iter().map(|h| h.key).collect::<Vec<_>>(), vec![500, 501], "by dot product");
        assert_eq!(ns.document(500).unwrap().vector_named("image"), Some(&image(500)[..]));
        assert!(ns.document(52).unwrap().vector_named("image").is_none(), "older documents have none");
    }
    // Everything else as before.
    check_as(&dir, "with a named vector", &[500, 501], more());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A namespace of one vector field is written as it was before named vectors: its manifest,
/// logs, segments and schema of the formats an earlier build reads, by metric. One of several
/// writes the formats that have them, and a segment of the first field's vectors alone is still
/// version 8.
#[test]
fn formats_by_vector_fields() {
    let dir = std::env::temp_dir().join(format!("hinny-format-fields-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let db = Database::open(&dir).unwrap();
    let write = |name: &str, schema: Schema, doc: Document| -> PathBuf {
        let ns = db.namespace(name, schema).unwrap();
        ns.upsert(doc).unwrap();
        ns.flush().unwrap();
        drop(ns);
        dir.join(name)
    };
    let header = |at: &Path| -> [u8; 8] { std::fs::read(&named_files(at, ".swt")[0]).unwrap()[192..200].try_into().unwrap() };
    let cosine = write("cosine", Schema::new().text("body", 1.0).vector(3), Document::new(1).text("body", "a").vector(vec![1.0, 2.0, 3.0]));
    assert_eq!((head(&cosine.join("manifest")).as_str(), segment_versions(&cosine), head(&cosine.join("schema")).as_str()), ("fugudb-index 7", vec![8], "fugudb schema 2"));
    assert_eq!(file_version(logs(&cosine).last().unwrap(), 8), 7);
    assert_eq!(header(&cosine), [0; 8], "no extension directory");
    let dot = write("dot", Schema::new().text("body", 1.0).vector_with(3, Metric::Dot), Document::new(1).text("body", "a").vector(vec![1.0, 2.0, 3.0]));
    assert_eq!((head(&dot.join("manifest")).as_str(), segment_versions(&dot), head(&dot.join("schema")).as_str()), ("fugudb-index 8", vec![9], "fugudb schema 5"));
    assert_eq!(file_version(logs(&dot).last().unwrap(), 8), 7, "a log of one field is as it was, whatever the metric");
    assert_eq!(header(&dot), [0; 8]);
    // One named field alone: the index is as one of a default vector's (the name is the
    // schema's).
    let one = write("one", Schema::new().vector_named("v", 3), Document::new(1).vector_named("v", vec![1.0, 2.0, 3.0]));
    assert_eq!((head(&one.join("manifest")).as_str(), segment_versions(&one), head(&one.join("schema")).as_str()), ("fugudb-index 7", vec![8], "fugudb schema 6"));
    // Several fields.
    let several = || Schema::new().text("body", 1.0).vector(3).vector_named_with("title vec", 2, Metric::Dot);
    let first = write("several", several(), Document::new(1).text("body", "a").vector(vec![1.0, 2.0, 3.0]));
    let manifest = std::fs::read_to_string(first.join("manifest")).unwrap();
    assert!(manifest.starts_with("fugudb-index 9\n") && manifest.contains("\nvectors cosine dot\n"), "{manifest}");
    assert_eq!(segment_versions(&first), vec![8], "the first field's vectors alone");
    assert_eq!(std::fs::read_to_string(first.join("schema")).unwrap(), "fugudb schema 6\ntext 1 plain body\nvector 3\nvectorfield 2 dot title vec\n");
    assert_eq!(file_version(logs(&first).last().unwrap(), 8), 9);
    write("several", several(), Document::new(2).text("body", "b").vector_named("title vec", vec![1.0, 2.0]));
    assert_eq!(segment_versions(&first), vec![8, 10]);
    let ns = db.namespace("several", several()).unwrap();
    ns.optimize().unwrap();
    assert_eq!(segment_versions(&first), vec![10]);
    assert_eq!(ns.query().vector_named("title vec", vec![1.0, 0.0]).run().unwrap()[0].key, 2);
    assert_eq!(ns.query().vector(vec![1.0, 2.0, 3.0]).run().unwrap()[0].key, 1);
    drop(ns);
    // A build that reads up to format 8 refuses these by number; this one refuses anything
    // past 9.
    std::fs::write(first.join("manifest"), "fugudb-index 10\nnext 5\n").unwrap();
    assert!(Index::open_read_only(&first, 1).err().unwrap().to_string().contains("format 10, written by a newer hinny"));
    drop(db);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A version 10 segment's extension directory: an extension this build doesn't know is
/// skipped unless the segment says it's needed to read it, and then the segment is refused
/// with its tag named.
#[test]
fn unknown_segment_extensions() {
    let dir = std::env::temp_dir().join(format!("hinny-format-extensions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let db = Database::open(&dir).unwrap();
    let ns = db.namespace("docs", Schema::new().vector(2).vector_named("other", 2)).unwrap();
    ns.upsert(Document::new(1).vector(vec![1.0, 0.0]).vector_named("other", vec![0.0, 1.0])).unwrap();
    ns.flush().unwrap();
    drop(ns);
    let docs = dir.join("docs");
    let path = named_files(&docs, ".swt").remove(0);
    let original = std::fs::read(&path).unwrap();
    assert_eq!(file_version(&path, 4), 10);
    // A directory of two at the end of the file: the one there was, and one of a newer build's.
    let with = |flags: u32, covered: bool| -> Vec<u8> {
        let mut b = original.clone();
        let at = u64::from_le_bytes(b[192..200].try_into().unwrap()) as usize;
        assert_eq!(&b[at..at + 4], b"EXTS");
        let vecs = b[at + 8..at + 32].to_vec();
        if covered {
            b.truncate(u64::from_le_bytes(original[184..192].try_into().unwrap()) as usize);
        }
        b.resize(b.len().next_multiple_of(8), 0);
        let payload = b.len() as u64;
        b.extend_from_slice(&[7, 7, 7, 7, 0, 0, 0, 0]);
        let directory = b.len() as u64;
        b.extend_from_slice(b"EXTS");
        b.extend_from_slice(&2u32.to_le_bytes());
        b.extend_from_slice(&vecs);
        b.extend_from_slice(b"ZZZZ");
        b.extend_from_slice(&flags.to_le_bytes());
        b.extend_from_slice(&payload.to_le_bytes());
        b.extend_from_slice(&4u64.to_le_bytes());
        b[192..200].copy_from_slice(&directory.to_le_bytes());
        if covered {
            let end = b.len();
            b[184..192].copy_from_slice(&(end as u64).to_le_bytes());
            let chunks: Vec<_> = b[256..].chunks(1 << 20).map(crc32fast::hash).collect();
            b.extend_from_slice(b"SUMS");
            b.extend_from_slice(&(1u32 << 20).to_le_bytes());
            b.extend_from_slice(&(chunks.len() as u32).to_le_bytes());
            for sum in chunks { b.extend_from_slice(&sum.to_le_bytes()); }
            b.extend_from_slice(&crc32fast::hash(&b[end..]).to_le_bytes());
        }
        let sum = crc32fast::hash(&b[..252]);
        b[252..256].copy_from_slice(&sum.to_le_bytes());
        b
    };
    std::fs::write(&path, with(0, false)).unwrap();
    assert_eq!(Index::open_read_only(&docs, 1).err().unwrap().kind(), std::io::ErrorKind::InvalidData);
    std::fs::write(&path, with(0, true)).unwrap();
    let ix = Index::open_read_only(&docs, 1).unwrap();
    assert_eq!(ix.nearest_in(1, &[0.0, 1.0], 1, None, 0)[0].key, 1, "an optional extension is passed over");
    assert_eq!(ix.view().verify().unwrap().segments, 1);
    drop(ix);
    std::fs::write(&path, with(1, true)).unwrap();
    for e in [Index::open_read_only(&docs, 1).err().unwrap(), Database::open(&dir).unwrap().open_namespace("docs").err().unwrap()] {
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
        assert!(e.to_string().contains("\"ZZZZ\""), "{e}");
    }
    let ext = u64::from_le_bytes(original[192..200].try_into().unwrap()) as usize;
    let vecs = u64::from_le_bytes(original[ext+16..ext+24].try_into().unwrap()) as usize;
    let sums = u64::from_le_bytes(original[184..192].try_into().unwrap());
    for slot in [168, vecs + 12] {
        let start = u64::from_le_bytes(original[slot..slot+8].try_into().unwrap());
        for offset in [start + 1, sums, u64::MAX] {
            let mut bytes = original.clone();
            bytes[slot..slot+8].copy_from_slice(&offset.to_le_bytes());
            let crc = crc32fast::hash(&bytes[..252]);
            bytes[252..256].copy_from_slice(&crc.to_le_bytes());
            std::fs::write(&path, bytes).unwrap();
            assert_eq!(Index::open_read_only(&docs, 1).err().unwrap().kind(), std::io::ErrorKind::InvalidData);
        }
    }
    // A damaged directory is refused too.
    let mut damaged = original.clone();
    let at = u64::from_le_bytes(damaged[192..200].try_into().unwrap()) as usize;
    damaged[at + 4..at + 8].copy_from_slice(&u32::MAX.to_le_bytes());
    let sum = crc32fast::hash(&damaged[..252]);
    damaged[252..256].copy_from_slice(&sum.to_le_bytes());
    std::fs::write(&path, damaged).unwrap();
    assert_eq!(Index::open_read_only(&docs, 1).err().unwrap().kind(), std::io::ErrorKind::InvalidData);
    std::fs::write(&path, &original).unwrap();
    assert!(Index::open_read_only(&docs, 1).is_ok());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Records of several vectors are logged and replayed after a crash, each field's by its own
/// metric; the log written before the index had several fields is of the earlier format and
/// holds none of them, and a torn last record is dropped.
#[test]
fn logs_of_several_vectors_replay_after_a_crash() {
    let dir = std::env::temp_dir().join(format!("hinny-format-wal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let doc = |key: u64, vectors: Vec<(u16, Vec<f32>)>| Doc { key, version: 1, passages: vec![vec![format!("doc {key}")]], attrs: vec![], vectors };
    let mut ix = Index::open(&dir, 1).unwrap();
    ix.upsert(&doc(1, vec![(0, vec![3.0, 4.0])])).unwrap();
    let before = logs(&dir);
    ix.set_vectors(vec![Metric::Cosine, Metric::Euclidean]).unwrap();
    let after = logs(&dir);
    assert_eq!(after.len(), before.len() + 1, "a log of its own for several fields");
    assert_eq!((file_version(&before[0], 8), file_version(after.last().unwrap(), 8)), (7, 9));
    // A field the index doesn't have, and a field given twice, are refused.
    assert!(ix.upsert(&doc(9, vec![(2, vec![1.0, 1.0])])).is_err());
    assert!(ix.upsert(&doc(9, vec![(1, vec![1.0, 1.0]), (1, vec![2.0, 2.0])])).is_err());
    ix.write(&[Op::Put(&doc(2, vec![(0, vec![1.0, 0.0]), (1, vec![10.0, 10.0])])), Op::Put(&doc(3, vec![(1, vec![20.0, 20.0])])), Op::Delete(1)]).unwrap();
    ix.upsert(&doc(4, vec![(1, vec![30.0, 30.0]), (0, vec![0.0, 2.0])])).unwrap();
    ix.upsert(&doc(5, vec![(0, vec![5.0, 5.0])])).unwrap();
    ix.simulate_crash();
    let check = |ix: &Index, five: bool, label: &str| {
        assert_eq!(ix.metrics(), vec![Metric::Cosine, Metric::Euclidean], "{label}");
        let mut keys: Vec<u64> = ix.versions().into_keys().collect();
        keys.sort_unstable();
        assert_eq!(keys, if five { vec![2, 3, 4, 5] } else { vec![2, 3, 4] }, "{label}");
        let v = ix.view();
        assert_eq!(v.document(2).unwrap().vectors, vec![Some(vec![1.0, 0.0]), Some(vec![10.0, 10.0])], "{label}");
        assert_eq!(v.document(3).unwrap().vectors, vec![None, Some(vec![20.0, 20.0])], "{label}");
        assert_eq!(v.document(4).unwrap().vectors, vec![Some(vec![0.0, 1.0]), Some(vec![30.0, 30.0])], "{label}: the first field's normalized, the second's as it came");
        let near: Vec<(u64, f32)> = ix.nearest_in(1, &[21.0, 20.0], 3, None, 0).iter().map(|f| (f.key, f.score)).collect();
        assert_eq!(near, vec![(3, -1.0), (4, -181.0), (2, -221.0)], "{label}: by Euclidean distance");
        assert_eq!(ix.nearest(&[0.0, 1.0], 1, None, 0)[0].key, 4, "{label}");
    };
    let ix = Index::open(&dir, 1).unwrap();
    check(&ix, true, "replayed");
    // Killed again, the newest record torn.
    ix.simulate_crash();
    let newest = logs(&dir).into_iter().rev().find(|p| std::fs::metadata(p).unwrap().len() > 12).unwrap();
    let bytes = std::fs::read(&newest).unwrap();
    std::fs::write(&newest, &bytes[..bytes.len() - 20]).unwrap();
    let ix = Index::open(&dir, 1).unwrap();
    check(&ix, false, "the torn record dropped");
    let read_only = Index::open_read_only(&dir, 1).unwrap();
    drop(ix);
    check(&read_only, false, "read only");
    drop(read_only);
    let mut ix = Index::open(&dir, 1).unwrap();
    ix.checkpoint().unwrap();
    check(&ix, false, "flushed");
    drop(ix);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn checksum_valid_invalid_vector_records_preserve_the_wal() {
    let dir = std::env::temp_dir().join(format!("hinny-semantic-wal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut ix = Index::open(&dir, 1).unwrap();
    ix.set_vectors(vec![Metric::Euclidean, Metric::Euclidean]).unwrap();
    let doc = |key| Doc { key, version: 1, passages: vec![], attrs: vec![], vectors: vec![(0, vec![1.0]), (1, vec![2.0])] };
    ix.upsert(&doc(1)).unwrap();
    ix.upsert(&doc(2)).unwrap();
    ix.simulate_crash();
    let path = logs(&dir).pop().unwrap();
    let original = std::fs::read(&path).unwrap();
    // In the first frame, after the fixed PUT prefix, tag and count, two vectors of one float.
    let payload = 12 + 8;
    let end = payload + u32::from_le_bytes(original[12..16].try_into().unwrap()) as usize;
    let second = payload + 23 + 2 + 10;
    assert_eq!(&original[second..second + 2], &1u16.to_le_bytes());
    for field in [0u16, 2u16] {
        let mut bytes = original.clone();
        bytes[second..second + 2].copy_from_slice(&field.to_le_bytes());
        let crc = crc32fast::hash(&bytes[payload..end]);
        bytes[16..20].copy_from_slice(&crc.to_le_bytes());
        std::fs::write(&path, &bytes).unwrap();
        for e in [Index::open(&dir, 1).err().unwrap(), Index::open_read_only(&dir, 1).err().unwrap()] {
            assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
        }
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
    std::fs::write(&path, original).unwrap();
    let ix = Index::open(&dir, 1).unwrap();
    assert_eq!(ix.versions().len(), 2);
    drop(ix);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn namespace_replay_checks_even_the_first_vectors_dimensions() {
    let dir = std::env::temp_dir().join(format!("hinny-wal-dimensions-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let db = Database::open(&dir).unwrap();
    drop(db.namespace("docs", Schema::new().vector(2)).unwrap());
    let docs = dir.join("docs");
    let mut ix = Index::open(&docs, 1).unwrap();
    ix.upsert(&Doc { key: 1, version: 1, passages: vec![], attrs: vec![], vectors: vec![(0, vec![1.0])] }).unwrap();
    ix.simulate_crash();
    let path = logs(&docs).pop().unwrap();
    let bytes = std::fs::read(&path).unwrap();
    for e in [db.open_read_only("docs").err().unwrap(), db.open_namespace("docs").err().unwrap()] {
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
    }
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    std::fs::remove_dir_all(dir).unwrap();
}
