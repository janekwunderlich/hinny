//! Named vector fields: a schema's several embeddings of a document, each with its own
//! dimensions, metric and clusters, any of them given per document, searched one by one or
//! fused together and with text.

use std::collections::{HashMap, HashSet};

use hinny::index::{Doc, Index};
use hinny::{Database, Document, Fusion, Metric, Patch, Schema, VectorField, attr};

fn db(name: &str) -> (Database, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("hinny-named-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    (Database::open(&dir).unwrap(), dir)
}

/// A default vector (cosine), and two named ones: one compared by dot product (a name with a
/// space), one by Euclidean distance.
fn schema() -> Schema {
    Schema::new().text("title", 1.0).int("n").vector(3).vector_named_with("title vec", 2, Metric::Dot).vector_named_with("image", 2, Metric::Euclidean)
}

const DOCS: u64 = 30;

// Each field's vectors are apart along one line, so that every query below ranks them in an
// order without ties: by key for the default vector and the title's, by distance from 7.5 for
// the image's.
fn default_vector(k: u64) -> Vec<f32> {
    let a = k as f32 * 0.05;
    vec![a.cos(), a.sin(), 0.3]
}

fn title_vector(k: u64) -> Vec<f32> {
    vec![k as f32 * 0.1 + 0.5, 1.0]
}

fn image_vector(k: u64) -> Vec<f32> {
    vec![k as f32 * 0.25, 2.0]
}

// Some documents lack some vectors: the default one every third, the title's every fifth, the
// image's every other.
fn has_default(k: u64) -> bool {
    k % 3 != 2
}

fn has_title(k: u64) -> bool {
    !k.is_multiple_of(5)
}

fn has_image(k: u64) -> bool {
    k.is_multiple_of(2)
}

fn document(k: u64) -> Document {
    let words = if k.is_multiple_of(2) { "even ".repeat(1 + (k % 3) as usize) } else { "odd ".to_string() };
    let mut d = Document::new(k).text("title", format!("{words}doc")).int("n", (k * 7 % 11) as i64);
    if has_default(k) {
        d = d.vector(default_vector(k));
    }
    if has_title(k) {
        d = d.vector_named("title vec", title_vector(k));
    }
    if has_image(k) {
        d = d.vector_named("image", image_vector(k));
    }
    d
}

fn fill(db: &Database) -> hinny::Namespace {
    let ns = db.namespace("docs", schema()).unwrap();
    ns.upsert_many((0..DOCS).map(document)).unwrap();
    ns
}

const Q_DEFAULT: [f32; 3] = [1.0, 0.0, 0.3];
const Q_TITLE: [f32; 2] = [1.0, 0.0];
const Q_IMAGE: [f32; 2] = [7.5, 2.0];

/// A retriever's ranking alone, as a query of it alone returns it: (key, raw score), best first.
fn ranking(q: hinny::Query<'_>) -> Vec<(u64, f32)> {
    q.limit(100).run().unwrap().iter().map(|h| (h.key, h.score)).collect()
}

/// What fusing these rankings with these weights gives each key, worked out here.
fn expected(lists: &[(Vec<(u64, f32)>, f32)], fusion: Fusion) -> HashMap<u64, f32> {
    let mut out: HashMap<u64, f32> = HashMap::new();
    for (list, w) in lists {
        let (lo, hi) = list.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &(_, s)| (lo.min(s), hi.max(s)));
        for (rank, &(k, s)) in list.iter().enumerate() {
            let x = match fusion {
                Fusion::Convex { .. } => if hi > lo { (s - lo) / (hi - lo) } else { 1.0 },
                Fusion::Rrf { k: rk } => 1.0 / (rk + rank as f32 + 1.0),
            };
            *out.entry(k).or_default() += w * x;
        }
    }
    out
}

fn fused_as_expected(hits: &[hinny::Hit], want: &HashMap<u64, f32>, label: &str) {
    assert_eq!(hits.len(), want.len().min(100), "{label}: every candidate");
    for h in hits {
        assert!((h.score - want[&h.key]).abs() < 1e-5, "{label}: {} scored {} for {}", h.key, h.score, want[&h.key]);
    }
    for w in hits.windows(2) {
        assert!(w[0].score > w[1].score || (w[0].score == w[1].score && w[0].key < w[1].key), "{label}: best first");
    }
}

#[test]
fn schemas_declare_named_vector_fields() {
    let (db, dir) = db("schema");
    let refused = |s: Schema, what: &str| {
        let e = db.namespace("bad", s).err().unwrap_or_else(|| panic!("{what}: accepted"));
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "{what}: {e}");
    };
    refused(Schema::new().vector_named("", 3), "a named field without a name");
    refused(Schema::new().vector_named("_fugu.v", 3), "a reserved name");
    refused(Schema::new().text("title", 1.0).vector_named("title", 3), "a text field's name");
    refused(Schema::new().sparse("terms").vector_named("terms", 3), "a sparse field's name");
    refused(Schema::new().int("n").vector_named("n", 3), "an attribute's name");
    refused(Schema::new().vector_named("v", 3).vector_named_with("v", 4, Metric::Dot).vector_named("w", 0), "no dimensions");
    refused(Schema::new().vector(0), "a default vector of no dimensions");
    // Declaring one twice is declaring it again (as `vector` twice is).
    assert_eq!(Schema::new().vector_named("v", 3).vector_named_with("v", 4, Metric::Dot).vectors, vec![VectorField { name: "v".into(), dims: 4, metric: Metric::Dot }]);
    // The default vector is the field named "", in the order declared, and mirrored.
    let s = schema();
    assert_eq!(s.vectors.iter().map(|f| (f.name.as_str(), f.dims, f.metric)).collect::<Vec<_>>(), vec![("", 3, Metric::Cosine), ("title vec", 2, Metric::Dot), ("image", 2, Metric::Euclidean)]);
    assert_eq!((s.vector, s.metric), (Some(3), Metric::Cosine));
    // Setting the default vector's fields alone (as callers from before named fields did) is
    // the same as declaring it.
    let mut legacy = Schema::new().vector_named("img", 2);
    legacy.vector = Some(4);
    legacy.metric = Metric::Dot;
    let ns = db.namespace("legacy", legacy).unwrap();
    assert_eq!(ns.schema().vectors, vec![VectorField { name: "img".into(), dims: 2, metric: Metric::Cosine }, VectorField { name: String::new(), dims: 4, metric: Metric::Dot }]);
    drop(ns);

    let ns = db.namespace("docs", schema()).unwrap();
    drop(ns);
    // The schema as it was saved, the name with a space in it.
    let reopened = db.open_namespace("docs").unwrap();
    assert_eq!(reopened.schema().vectors, schema().vectors);
    drop(reopened);
    // Fields can be added at the end; never moved, changed or taken away.
    db.namespace("docs", schema().vector_named("more", 5)).unwrap();
    for (s, what) in [
        (Schema::new().text("title", 1.0).int("n").vector(3).vector_named_with("image", 2, Metric::Euclidean).vector_named_with("title vec", 2, Metric::Dot).vector_named("more", 5), "moved"),
        (schema().vector_named("more", 6), "other dimensions"),
        (schema().vector_named_with("more", 5, Metric::Dot), "another metric"),
        (schema(), "taken away"),
    ] {
        let e = db.namespace("docs", s).err().unwrap_or_else(|| panic!("{what}: accepted"));
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "{what}: {e}");
    }
    // A namespace without a default vector can gain one, at the end.
    let ns = db.namespace("late", Schema::new().vector_named("a", 2)).unwrap();
    ns.upsert(Document::new(1).vector_named("a", vec![1.0, 0.0])).unwrap();
    drop(ns);
    let ns = db.namespace("late", Schema::new().vector_named("a", 2).vector(3)).unwrap();
    ns.upsert(Document::new(2).vector(vec![0.0, 1.0, 0.0])).unwrap();
    assert_eq!(ns.query().vector(vec![0.0, 1.0, 0.0]).run().unwrap()[0].key, 2);
    assert_eq!(ns.query().vector_named("a", vec![1.0, 0.0]).run().unwrap()[0].key, 1);
    drop(ns);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn documents_have_any_of_their_vector_fields() {
    let (db, dir) = db("documents");
    let ns = fill(&db);
    for stage in ["in memory", "flushed"] {
        for k in 0..DOCS {
            let d = ns.document(k).unwrap();
            assert_eq!(d.vector.is_some(), has_default(k), "{stage}: {k}");
            let named: Vec<&str> = d.vectors.iter().map(|(n, _)| n.as_str()).collect();
            let want: Vec<&str> = [(has_title(k), "title vec"), (has_image(k), "image")].iter().filter(|(has, _)| *has).map(|(_, n)| *n).collect();
            assert_eq!(named, want, "{stage}: {k}'s named vectors, in the schema's order, the default one apart");
            // Kept as the metric keeps them: normalized for cosine, as they came otherwise (in
            // half precision).
            if let Some(v) = d.vector_named("image") {
                assert!(v.iter().zip(image_vector(k)).all(|(a, b)| (a - b).abs() < 1e-2), "{stage}: {k}: {v:?}");
            }
            if let Some(v) = d.vector_named("") {
                assert!((v.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 1e-2, "{stage}: normalized");
            }
            assert_eq!(d.vector_named(""), d.vector.as_deref());
        }
        assert_eq!(ns.snapshot().document(4).unwrap(), ns.document(4).unwrap(), "{stage}: from a snapshot");
        ns.flush().unwrap();
    }
    // What a document can't have.
    for (d, what) in [
        (Document::new(99).vector_named("nope", vec![1.0, 2.0]), "a field the schema hasn't"),
        (Document::new(99).vector_named("image", vec![1.0, 2.0, 3.0]), "other dimensions"),
        (Document::new(99).vector(vec![1.0, 2.0]), "the default vector of other dimensions"),
    ] {
        let e = ns.upsert(d).err().unwrap_or_else(|| panic!("{what}: accepted"));
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "{what}: {e}");
    }
    assert!(ns.upsert(Document::new(99).vector_named("image", vec![f32::NAN, 1.0])).is_err(), "not finite");
    assert!(ns.get(99).is_none(), "nothing refused was written");
    // `vector_named("")` is the default vector.
    ns.upsert(Document::new(99).vector_named("", vec![0.0, 0.0, 1.0])).unwrap();
    assert_eq!(ns.document(99).unwrap().vector, Some(vec![0.0, 0.0, 1.0]));
    drop(ns);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn queries_search_named_fields_alone_and_fused() {
    let (db, dir) = db("queries");
    let ns = fill(&db);
    for stage in ["in memory", "flushed", "merged"] {
        // One named field alone: its own scores, by its own metric.
        let title = ns.query().vector_named("title vec", Q_TITLE.to_vec()).limit(100).run().unwrap();
        assert_eq!(title.iter().map(|h| h.key).collect::<Vec<_>>(), (0..DOCS).rev().filter(|&k| has_title(k)).collect::<Vec<_>>(), "{stage}: by dot product");
        for h in &title {
            let want = h.key as f32 * 0.1 + 0.5;
            assert!((h.score - want).abs() < 1e-2, "{stage}: {} scored {}", h.key, h.score);
            assert_eq!((h.vector_score, h.text_score), (Some(h.score), None), "{stage}");
            assert_eq!(h.vector_scores, vec![("title vec".to_string(), h.score)], "{stage}");
        }
        let image = ns.query().vector_named("image", Q_IMAGE.to_vec()).limit(3).run().unwrap();
        assert_eq!(image.iter().map(|h| h.key).collect::<Vec<_>>(), vec![28, 26, 24], "{stage}: by distance");
        assert!(image[0].score <= 0.0, "{stage}: a distance negated");
        // The default vector, by `vector` or by its name.
        let default = ranking(ns.query().vector(Q_DEFAULT.to_vec()));
        assert_eq!(default, ranking(ns.query().vector_named("", Q_DEFAULT.to_vec())), "{stage}");
        assert_eq!(default.iter().map(|h| h.0).collect::<Vec<_>>(), (0..DOCS).filter(|&k| has_default(k)).collect::<Vec<_>>(), "{stage}: by cosine");

        // Two fields fused (min–max scaled, an equal share each), and by rank.
        let image_ranking = ranking(ns.query().vector_named("image", Q_IMAGE.to_vec()));
        let title_ranking = ranking(ns.query().vector_named("title vec", Q_TITLE.to_vec()));
        let both = ns.query().vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).limit(100).run().unwrap();
        fused_as_expected(&both, &expected(&[(default.clone(), 0.5), (image_ranking.clone(), 0.5)], Fusion::default()), &format!("{stage}: convex"));
        for h in &both {
            let scores: Vec<&str> = h.vector_scores.iter().map(|(n, _)| n.as_str()).collect();
            let want: Vec<&str> = [(has_default(h.key), ""), (has_image(h.key), "image")].iter().filter(|(has, _)| *has).map(|(_, n)| *n).collect();
            assert_eq!(scores, want, "{stage}: {}'s scores, in the schema's order", h.key);
            assert_eq!(h.vector_score, h.vector_scores.iter().find(|(n, _)| n.is_empty()).map(|(_, s)| *s), "{stage}: the default vector's");
        }
        let rrf = ns.query().vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).fusion(Fusion::Rrf { k: 60.0 }).limit(100).run().unwrap();
        fused_as_expected(&rrf, &expected(&[(default.clone(), 0.5), (image_ranking.clone(), 0.5)], Fusion::Rrf { k: 60.0 }), &format!("{stage}: rrf"));
        // Weighted: three to one.
        let weighted = ns.query().vector_named("title vec", Q_TITLE.to_vec()).vector_named("image", Q_IMAGE.to_vec()).vector_weight("image", 3.0).limit(100).run().unwrap();
        fused_as_expected(&weighted, &expected(&[(title_ranking.clone(), 0.25), (image_ranking.clone(), 0.75)], Fusion::default()), &format!("{stage}: weighted"));
        assert!(weighted.iter().all(|h| h.vector_score.is_none()), "{stage}: two named fields: no one vector score");
        // A weight for a field the query doesn't search changes nothing.
        let ignored = ns.query().vector_named("title vec", Q_TITLE.to_vec()).vector_named("image", Q_IMAGE.to_vec()).vector_weight("image", 3.0).vector_weight("", 9.0).limit(100).run().unwrap();
        assert_eq!(ignored, weighted, "{stage}");

        // Hybrid: the text has its weight, the vector fields share the rest.
        let text = ranking(ns.query().text("even"));
        let hybrid = ns.query().text("even").vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).limit(100).run().unwrap();
        fused_as_expected(&hybrid, &expected(&[(text.clone(), 0.5), (default.clone(), 0.25), (image_ranking.clone(), 0.25)], Fusion::default()), &format!("{stage}: hybrid"));
        assert!(hybrid.iter().any(|h| h.text_score.is_some() && h.vector_scores.len() == 2), "{stage}");
        let leaning = ns.query().text("even").vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).text_weight(0.2).vector_weight("", 1.0).vector_weight("image", 3.0).limit(100).run().unwrap();
        fused_as_expected(&leaning, &expected(&[(text.clone(), 0.2), (default.clone(), 0.2), (image_ranking.clone(), 0.6)], Fusion::default()), &format!("{stage}: hybrid, weighted"));
        let rrf = ns.query().text("even").vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).fusion(Fusion::Rrf { k: 60.0 }).limit(100).run().unwrap();
        fused_as_expected(&rrf, &expected(&[(text.clone(), 1.0), (default.clone(), 0.5), (image_ranking.clone(), 0.5)], Fusion::Rrf { k: 60.0 }), &format!("{stage}: hybrid rrf"));
        // Text and one named field: as text and the default vector always were.
        let one = ns.query().text("even").vector_named("image", Q_IMAGE.to_vec()).limit(100).run().unwrap();
        fused_as_expected(&one, &expected(&[(text.clone(), 0.5), (image_ranking.clone(), 0.5)], Fusion::default()), &format!("{stage}: text and one field"));
        assert!(one.iter().filter(|h| has_image(h.key)).all(|h| h.vector_score.is_some()), "{stage}: the lone field's score");

        // What fusion saw.
        let (hits, stats) = ns.query().vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).limit(5).explain().unwrap();
        let stats = stats.expect("two vector fields are fused");
        assert_eq!(hits.len(), 5);
        assert_eq!((stats.lexical.depth, stats.lexical.found), (0, 0), "{stage}: no text");
        assert_eq!(stats.vectors.iter().map(|(n, r)| (n.as_str(), r.depth, r.found)).collect::<Vec<_>>(), vec![("", 100, default.len()), ("image", 100, image_ranking.len())], "{stage}");
        assert_eq!(stats.vector, stats.vectors[0].1, "{stage}: the default vector's");
        let (d, i): (HashSet<u64>, HashSet<u64>) = (default.iter().map(|h| h.0).collect(), image_ranking.iter().map(|h| h.0).collect());
        assert_eq!((stats.both, stats.fused), (d.intersection(&i).count(), d.union(&i).count()), "{stage}");
        let (_, stats) = ns.query().vector_named("image", Q_IMAGE.to_vec()).vector_named("title vec", Q_TITLE.to_vec()).explain().unwrap();
        assert_eq!(stats.unwrap().vector.found, title_ranking.len(), "{stage}: without the default vector, the first field's");
        let (_, stats) = ns.query().text("even").vector_named("image", Q_IMAGE.to_vec()).candidates(50, 7).limit(5).explain().unwrap();
        let stats = stats.unwrap();
        assert_eq!((stats.lexical.depth, stats.vector.depth, stats.vectors.len()), (50, 7, 1), "{stage}: budgets per retriever");
        assert!(ns.query().vector_named("image", Q_IMAGE.to_vec()).explain().unwrap().1.is_none(), "{stage}: one retriever, nothing fused");

        // Ordered by an attribute, and in pages, on top of the fusion.
        let fused = || ns.query().text("even").vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).vector_named("title vec", Q_TITLE.to_vec());
        let ten = fused().limit(10).run().unwrap();
        let pages: Vec<u64> = [0, 4, 8].iter().flat_map(|&o| fused().offset(o).limit(4).run().unwrap()).map(|h| h.key).take(10).collect();
        assert_eq!(pages, ten.iter().map(|h| h.key).collect::<Vec<_>>(), "{stage}: pages without gaps or overlaps");
        let ordered = fused().order_by("n", true).limit(10).run().unwrap();
        let mut want = ten.clone();
        want.sort_by_key(|h| std::cmp::Reverse(h.attr("n").cloned().map(|v| if let hinny::Value::Int(x) = v { x } else { 0 })));
        assert_eq!(ordered.iter().map(|h| h.key).collect::<Vec<_>>(), want.iter().map(|h| h.key).collect::<Vec<_>>(), "{stage}: the best ten, by n");
        let seven = fused().order_by("n", true).limit(7).run().unwrap();
        assert_eq!(fused().order_by("n", true).offset(3).limit(4).run().unwrap(), seven[3..].to_vec(), "{stage}: a page of them");
        // Filtered, in every retriever.
        let filtered = ns.query().vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).filter(attr("n").lte(3)).limit(100).run().unwrap();
        assert!(!filtered.is_empty() && filtered.iter().all(|h| matches!(h.attr("n"), Some(hinny::Value::Int(x)) if *x <= 3)), "{stage}");

        match stage {
            "in memory" => ns.flush().unwrap(),
            "flushed" => {
                ns.upsert_many((DOCS..DOCS + 5).map(|k| Document::new(k).text("title", "late"))).unwrap();
                ns.flush().unwrap();
                ns.optimize().unwrap();
                assert_eq!(ns.stats().segments, 1);
            }
            _ => {}
        }
    }
    drop(ns);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn queries_refuse_what_they_cant_search() {
    let (db, dir) = db("refused");
    let ns = fill(&db);
    let refused = |q: hinny::Query<'_>, what: &str| {
        let e = q.run().err().unwrap_or_else(|| panic!("{what}: accepted"));
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "{what}: {e}");
    };
    refused(ns.query().vector_named("nope", vec![1.0, 2.0]), "a field the schema hasn't");
    refused(ns.query().vector_named("image", vec![1.0, 2.0, 3.0]), "other dimensions");
    refused(ns.query().vector_named("image", vec![1.0, f32::NAN]), "not finite");
    refused(ns.query().vector(vec![1.0, f32::INFINITY, 0.0]), "the default vector, not finite");
    refused(ns.query().vector_named("image", vec![1.0, 2.0]).vector_named("image", vec![2.0, 1.0]), "a field twice");
    refused(ns.query().vector(Q_DEFAULT.to_vec()).vector_named("", Q_DEFAULT.to_vec()), "the default vector twice");
    refused(ns.query().vector_named("image", Q_IMAGE.to_vec()).vector_weight("image", -1.0), "a weight below 0");
    refused(ns.query().vector_named("image", Q_IMAGE.to_vec()).vector_weight("image", f32::NAN), "a weight that isn't a number");
    refused(ns.query().vector_named("image", Q_IMAGE.to_vec()).vector_weight("nope", 1.0), "a weight of a field the schema hasn't");
    refused(ns.query().vector_named("nope", Q_IMAGE.to_vec()).limit(0), "checked before the limit");
    // Weights of 0: the fields count for nothing (ties, in key order).
    let zero = ns.query().vector_named("image", Q_IMAGE.to_vec()).vector_named("title vec", Q_TITLE.to_vec()).vector_weight("image", 0.0).vector_weight("title vec", 0.0).limit(5).run().unwrap();
    assert_eq!(zero.iter().map(|h| (h.key, h.score)).collect::<Vec<_>>(), vec![(0, 0.0), (1, 0.0), (2, 0.0), (3, 0.0), (4, 0.0)]);
    // A namespace without a default vector has none to search.
    let named = db.namespace("named", Schema::new().vector_named("a", 2)).unwrap();
    named.upsert(Document::new(1).vector_named("a", vec![1.0, 0.0])).unwrap();
    refused(named.query().vector(vec![1.0, 0.0]), "no default vector");
    assert!(named.upsert(Document::new(2).vector(vec![1.0, 0.0])).is_err());
    assert_eq!(named.query().vector_named("a", vec![1.0, 0.0]).run().unwrap()[0].key, 1);
    drop((ns, named));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn patches_change_and_keep_named_vectors() {
    let (db, dir) = db("patches");
    let ns = fill(&db);
    for stage in ["in memory", "flushed"] {
        let before = ns.document(4).unwrap();
        // One field's vector replaced: the others stay.
        assert!(ns.patch(4, &Patch::new().vector_named("image", vec![9.0, 9.0])).unwrap());
        let after = ns.document(4).unwrap();
        assert_eq!(after.vector_named("image"), Some(&[9.0f32, 9.0][..]), "{stage}");
        assert_eq!((after.vector.clone(), after.vector_named("title vec").map(<[f32]>::to_vec)), (before.vector.clone(), before.vector_named("title vec").map(<[f32]>::to_vec)), "{stage}");
        assert_eq!(ns.query().vector_named("image", vec![9.0, 9.0]).limit(1).run().unwrap()[0].key, 4, "{stage}: searched by it");
        // A named field taken away, and the default vector cleared: the named ones stay.
        assert!(ns.patch(4, &Patch::new().remove("image")).unwrap());
        assert_eq!(ns.document(4).unwrap().vector_named("image"), None, "{stage}");
        assert!(ns.query().vector_named("image", vec![9.0, 9.0]).limit(100).run().unwrap().iter().all(|h| h.key != 4), "{stage}");
        assert!(ns.patch(4, &Patch::new().clear_vector()).unwrap());
        let cleared = ns.document(4).unwrap();
        assert_eq!((cleared.vector.is_none(), cleared.vectors.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>()), (true, vec!["title vec"]), "{stage}");
        // And given back.
        assert!(ns.patch(4, &Patch::new().vector(default_vector(4)).vector_named("image", image_vector(4)).int("n", 1)).unwrap());
        let back = ns.document(4).unwrap();
        assert_eq!((back.vector, back.vectors.len()), (before.vector, 2), "{stage}");
        ns.flush().unwrap();
    }
    // Refused, before any document is looked at.
    let none = attr("n").eq(1_000);
    for (p, what) in [
        (Patch::new().vector_named("nope", vec![1.0, 2.0]), "a field the schema hasn't"),
        (Patch::new().vector_named("image", vec![1.0]), "other dimensions"),
        (Patch::new().vector_named("image", vec![f32::NAN, 1.0]), "not finite"),
        (Patch::new().vector_named("image", vec![1.0, 2.0]).remove("image"), "given and taken away"),
        (Patch::new().vector(default_vector(1)).clear_vector(), "given and cleared"),
        (Patch::new().vector_named("", default_vector(1)).clear_vector(), "given by its name and cleared"),
        (Patch::new().remove("nope"), "taking away what isn't"),
        (Patch::new().remove(""), "the default vector isn't taken away by a name"),
    ] {
        let e = ns.patch_where(&none, &p).err().unwrap_or_else(|| panic!("{what}: accepted"));
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidInput, "{what}: {e}");
        assert!(ns.patch(1_000, &p).is_err(), "{what}: refused even without a document");
    }
    drop(ns);
    std::fs::remove_dir_all(dir).unwrap();
}

/// Rows of clustered vectors, as embeddings are: `topics` centres, each row one plus noise.
fn clustered(n: usize, dims: usize, topics: u64, seed: u64) -> Vec<Vec<f32>> {
    let mut state = seed | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 1_000_000) as f32 / 500_000.0 - 1.0
    };
    let centres: Vec<Vec<f32>> = (0..topics).map(|_| (0..dims).map(|_| 3.0 * next()).collect()).collect();
    (0..n).map(|i| centres[i % topics as usize].iter().map(|c| c + 0.5 * next()).collect()).collect()
}

/// Each field has generations of its own: a field with enough vectors trains clusters while a
/// smaller one beside it stays one cluster, compared exactly; segments with and without the
/// second field's vectors merge, and every field's search finds what an exact one does.
#[test]
fn each_field_has_its_own_generations() {
    let dir = std::env::temp_dir().join(format!("hinny-named-generations-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut ix = Index::open(&dir, 1).unwrap();
    ix.auto_merge = false;
    ix.set_vectors(vec![Metric::Cosine, Metric::Dot]).unwrap();
    let (big, small) = (clustered(6000, 24, 60, 7), clustered(1500, 8, 10, 11));
    // Three segments: the first field's alone (version 8, enough to train its clusters), then
    // both, then both again.
    let version = |_: &Index| -> Vec<u32> {
        let mut v: Vec<u32> = std::fs::read_dir(&dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".swt")).map(|e| u32::from_le_bytes(std::fs::read(e.path()).unwrap()[4..8].try_into().unwrap())).collect();
        v.sort_unstable();
        v
    };
    for (range, with_small) in [(0..4500, false), (4500..5250, true), (5250..6000, true)] {
        for i in range {
            let mut vectors = vec![(0u16, big[i].clone())];
            if with_small {
                vectors.push((1, small[i - 4500].clone()));
            }
            ix.upsert(&Doc { key: i as u64, version: 1, passages: vec![], attrs: vec![], vectors }).unwrap();
        }
        ix.checkpoint().unwrap();
    }
    assert_eq!(version(&ix), vec![8, 10, 10], "a segment of the first field's vectors alone is as it always was");
    let check = |ix: &Index, label: &str| {
        let mut hits = 0;
        for (field, rows) in [(0u16, &big), (1, &small)] {
            for q in rows.iter().step_by(97) {
                let want: HashSet<u64> = ix.nearest_exact_in(field, q, 10, None).iter().map(|f| f.key).collect();
                assert_eq!(want.len(), 10, "{label}");
                hits += ix.nearest_in(field, q, 10, None, 0).iter().filter(|f| want.contains(&f.key)).count();
            }
        }
        let total = 10 * (big.iter().step_by(97).count() + small.iter().step_by(97).count());
        assert!(hits as f64 >= 0.97 * total as f64, "{label}: recall {hits}/{total}");
        let s = ix.stats();
        assert_eq!(s.vector_fields.iter().map(|f| (f.dims, f.metric)).collect::<Vec<_>>(), vec![(24, Metric::Cosine), (8, Metric::Dot)], "{label}");
        assert_eq!(s.vector_fields[0].generations, 1, "{label}: the first field's clusters");
        assert!(s.vector_fields[0].clusters > 1, "{label}");
        assert_eq!((s.vector_fields[1].generations, s.vector_fields[1].clusters), (0, 0), "{label}: too few of the second's to cluster");
        assert_eq!((s.vector_generations, s.vector_clusters), (1, s.vector_fields[0].clusters), "{label}: the totals");
    };
    check(&ix, "three segments");
    ix.start_merge(true);
    ix.wait_merge().unwrap();
    assert_eq!((ix.stats().segments, version(&ix)), (1, vec![10]));
    check(&ix, "merged");
    let verified = ix.view().verify().unwrap();
    assert_eq!((verified.segments, verified.unchecked_segments), (1, 0));
    drop(ix);
    let ix = Index::open(&dir, 1).unwrap();
    check(&ix, "reopened");
    assert_eq!(ix.metrics(), vec![Metric::Cosine, Metric::Dot]);
    assert_eq!(ix.view().without_vectors_in(1), (0..4500).collect::<Vec<u64>>());
    assert!(ix.view().without_vectors().is_empty());
    drop(ix);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn forks_and_stats_carry_named_fields() {
    let (db, dir) = db("fork");
    let ns = fill(&db);
    ns.flush().unwrap();
    let fork = ns.fork("copy").unwrap();
    assert_eq!(fork.schema().vectors, schema().vectors);
    let q = || ns.query().vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).limit(100);
    let in_fork = |f: &hinny::Namespace| f.query().vector(Q_DEFAULT.to_vec()).vector_named("image", Q_IMAGE.to_vec()).limit(100).run().unwrap();
    assert_eq!(in_fork(&fork), q().run().unwrap());
    // Apart from now on.
    fork.patch(0, &Patch::new().remove("image")).unwrap();
    assert!(ns.document(0).unwrap().vector_named("image").is_some());
    assert!(fork.document(0).unwrap().vector_named("image").is_none());
    let s = fork.stats();
    assert_eq!(s.vector_fields.iter().map(|f| (f.name.as_str(), f.dims, f.metric)).collect::<Vec<_>>(), vec![("", 3, Metric::Cosine), ("title vec", 2, Metric::Dot), ("image", 2, Metric::Euclidean)]);
    let verified = fork.verify().unwrap();
    assert_eq!(verified.unchecked_segments, 0);
    drop((ns, fork));
    std::fs::remove_dir_all(dir).unwrap();
}
