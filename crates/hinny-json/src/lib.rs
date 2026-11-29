//! hinny's JSON: schemas, documents, batches of changes, queries and filters in; hits, attributes
//! and counts out. The shapes are the ones `crates/hinny-c/include/hinny.h` documents; the C
//! interface and the server both speak them through this crate, so a client written against one
//! reads the other.
//!
//! Errors are messages (`String`): everything here is about what the caller sent, so each says
//! what was wrong and what was expected. The engine's own errors (`std::io::Error`) come from the
//! calls the caller makes with what this crate builds.

use std::collections::HashMap;

use hinny::index::{Stats, Verified};
use hinny::{Analyzer, Change, Document, Filter, Fusion, FusionStats, Hit, Language, Metric, Namespace, Number, Patch, Query, Schema, StoredDocument, Value};
use hinny::{Kind, Snippet};
use serde_json::{Map, Value as Json, json};

pub type Fallible<T> = Result<T, String>;

// MARK: JSON in

pub fn parse(text: &str, what: &str) -> Fallible<Json> {
    serde_json::from_str(text).map_err(|e| format!("{what} isn't JSON: {e}"))
}

pub fn object<'a>(value: &'a Json, what: &str) -> Fallible<&'a Map<String, Json>> {
    value.as_object().ok_or_else(|| format!("{what} must be an object"))
}

/// A key: a number, or a string of digits (for languages whose numbers are doubles).
pub fn key(value: &Json) -> Fallible<u64> {
    match value {
        Json::Number(n) => n.as_u64().ok_or_else(|| format!("a key must be an integer from 0 to 2^64 - 1, not {n}")),
        Json::String(s) => s.parse().map_err(|_| format!("a key must be an integer, not {s:?}")),
        other => Err(format!("a key must be an integer, not {other}")),
    }
}

fn names(value: Option<&Json>, what: &str) -> Fallible<Vec<String>> {
    let Some(value) = value else { return Ok(Vec::new()) };
    value.as_array().ok_or_else(|| format!("{what} must be an array of names"))?.iter().map(|n| n.as_str().map(str::to_string).ok_or_else(|| format!("{what} must be an array of names"))).collect()
}

/// A schema from its JSON text.
pub fn schema(text: &str) -> Fallible<Schema> {
    schema_from(&parse(text, "the schema")?)
}

/// A schema from parsed JSON.
pub fn schema_from(value: &Json) -> Fallible<Schema> {
    let fields = object(value, "the schema")?;
    let mut schema = Schema::new();
    for (name, _) in fields {
        if !["text", "sparse", "ints", "floats", "strings", "tags", "vector", "vectors", "store_text"].contains(&name.as_str()) {
            return Err(format!("the schema has no part {name:?} (text, sparse, ints, floats, strings, tags, vector, vectors, store_text)"));
        }
    }
    if let Some(texts) = fields.get("text") {
        for field in texts.as_array().ok_or("the schema's text must be an array")? {
            // A name alone, a text analyzer, or an inline sparse field.
            let (name, boost, language, stopwords) = match field {
                Json::String(name) => (name.as_str(), 1.0, None, None),
                Json::Object(f) => {
                    for k in f.keys() {
                        if !["name", "boost", "language", "stopwords", "sparse"].contains(&k.as_str()) {
                            return Err(format!("a text field has no part {k:?} (name, boost, language, stopwords, sparse)"));
                        }
                    }
                    let name = f.get("name").and_then(Json::as_str).ok_or("a text field needs a name")?;
                    if f.get("sparse").map(|s| s.as_bool().ok_or("a text field's sparse must be true or false")).transpose()? == Some(true) {
                        if f.keys().any(|k| k != "name" && k != "sparse") {
                            return Err("an inline sparse field takes only name and sparse".into());
                        }
                        schema = schema.sparse(name);
                        continue;
                    }
                    (
                        name,
                        f.get("boost").map(|b| b.as_f64().ok_or("a text field's boost must be a number")).transpose()?.unwrap_or(1.0) as f32,
                        f.get("language").filter(|l| !l.is_null()).map(|l| l.as_str().ok_or("a text field's language must be a name")).transpose()?,
                        f.get("stopwords").filter(|s| !s.is_null()).map(|s| s.as_bool().ok_or("a text field's stopwords must be true or false")).transpose()?,
                    )
                }
                _ => return Err("a text field must be a name or an object".to_string()),
            };
            schema = match language {
                Some(l) => {
                    let lang = Language::from_name(l).ok_or_else(|| format!("no analyzer for the language {l:?}"))?;
                    let analyzer = Analyzer::language(lang).without_stopwords(stopwords.unwrap_or(true));
                    schema.text_with(name, boost, analyzer)
                }
                None => schema.text(name, boost),
            };
        }
    }
    for name in names(fields.get("sparse"), "the schema's sparse")? {
        schema = schema.sparse(&name);
    }
    for name in names(fields.get("ints"), "the schema's ints")? {
        schema = schema.int(&name);
    }
    for name in names(fields.get("floats"), "the schema's floats")? {
        schema = schema.float(&name);
    }
    for name in names(fields.get("strings"), "the schema's strings")? {
        schema = schema.string(&name);
    }
    for name in names(fields.get("tags"), "the schema's tags")? {
        schema = schema.tags(&name);
    }
    let default = fields.get("vector").filter(|d| !d.is_null()).map(|v| vector_part(v, "the schema's vector")).transpose()?;
    let named = vector_fields(fields.get("vectors"))?;
    // The default vector goes first, unless "vectors" names its place with an entry named "".
    let placed = named.iter().find(|(n, _, _)| n.is_empty());
    match (default, placed) {
        (Some((dims, metric)), Some((_, d, m))) if (dims, metric) != (*d, *m) => return Err(format!("the schema's vector is {} and its vectors' \"\" entry is {}: the default vector given twice, differently; give one", vector_described(dims, metric), vector_described(*d, *m))),
        (Some((dims, metric)), None) => schema = schema.vector_with(dims, metric),
        _ => {}
    }
    for (name, dims, metric) in named {
        schema = if name.is_empty() { schema.vector_with(dims, metric) } else { schema.vector_named_with(&name, dims, metric) };
    }
    if let Some(store) = fields.get("store_text") {
        schema = schema.store_text(store.as_bool().ok_or("the schema's store_text must be true or false")?);
    }
    Ok(schema)
}

/// A schema's vector (`what` says which): a number of dimensions (compared by cosine), or
/// {"dimensions", "metric"} with the metric "cosine", "euclidean" or "dot".
fn vector_part(value: &Json, what: &str) -> Fallible<(usize, Metric)> {
    vector_part_with(value, what, &[])
}

/// `vector_part`, with the other parts an object may have besides dimensions and metric (which
/// the caller reads).
fn vector_part_with(value: &Json, what: &str, also: &[&str]) -> Fallible<(usize, Metric)> {
    let dimensions = |d: Option<&Json>| -> Fallible<usize> { d.and_then(Json::as_u64).filter(|d| *d > 0).map(|d| d as usize).ok_or_else(|| format!("{what} must be a number of dimensions, or {{\"dimensions\": n, \"metric\": name}}")) };
    let Json::Object(parts) = value else { return Ok((dimensions(Some(value))?, Metric::Cosine)) };
    for name in parts.keys() {
        if !["dimensions", "metric"].contains(&name.as_str()) && !also.contains(&name.as_str()) {
            let known: Vec<&str> = also.iter().copied().chain(["dimensions", "metric"]).collect();
            return Err(format!("{what} has no part {name:?} ({})", known.join(", ")));
        }
    }
    let metric = match parts.get("metric").filter(|m| !m.is_null()) {
        None => Metric::Cosine,
        Some(m) => {
            let name = m.as_str().ok_or_else(|| format!("{what}'s metric must be a name (cosine, euclidean, dot)"))?;
            Metric::from_name(name).ok_or_else(|| format!("no vector metric {name:?} (cosine, euclidean, dot)"))?
        }
    };
    Ok((dimensions(parts.get("dimensions"))?, metric))
}

/// A vector's dimensions and metric in words, for an error: `384 (cosine)`.
fn vector_described(dims: usize, metric: Metric) -> String {
    format!("{dims} ({})", metric.name())
}

/// A schema's named vector fields, in the order the index numbers them: an array of
/// {"name", "dimensions", "metric"} (the metric optional: cosine), or for convenience an object
/// {"name": dimensions or {"dimensions", "metric"}}, whose fields come in the order of their
/// names (a JSON object's own order isn't kept). An entry named "" is the default vector's place
/// among them (`schema_json` writes one when the default vector isn't the first field).
fn vector_fields(value: Option<&Json>) -> Fallible<Vec<(String, usize, Metric)>> {
    let shape = "the schema's vectors must be an array of {\"name\", \"dimensions\", \"metric\"}, or an object of {\"name\": dimensions}";
    let fields: Vec<(String, usize, Metric)> = match value.filter(|v| !v.is_null()) {
        None => return Ok(Vec::new()),
        Some(Json::Array(entries)) => entries
            .iter()
            .map(|entry| {
                if !entry.is_object() {
                    return Err(shape.to_string());
                }
                let name = entry.get("name").ok_or("each of the schema's vectors needs a name")?.as_str().ok_or("a vector field's name must be a string")?;
                let (dims, metric) = vector_part_with(entry, &format!("the schema's vector field {name:?}"), &["name"])?;
                Ok((name.to_string(), dims, metric))
            })
            .collect::<Fallible<_>>()?,
        Some(Json::Object(entries)) => entries
            .iter()
            .map(|(name, part)| {
                let (dims, metric) = vector_part(part, &format!("the schema's vector field {name:?}"))?;
                Ok((name.clone(), dims, metric))
            })
            .collect::<Fallible<_>>()?,
        Some(_) => return Err(shape.to_string()),
    };
    for (i, (name, _, _)) in fields.iter().enumerate() {
        if fields[..i].iter().any(|(n, _, _)| n == name) {
            return Err(format!("the schema's vectors have {name:?} twice"));
        }
    }
    Ok(fields)
}

/// Weighted terms, {"term": weight}.
pub fn terms(value: &Json, what: &str) -> Fallible<Vec<(String, f32)>> {
    object(value, what)?.iter().map(|(t, w)| w.as_f64().map(|w| (t.clone(), w as f32)).ok_or_else(|| format!("{what}: the weight of {t:?} must be a number"))).collect()
}

/// A vector given as a JSON array of numbers.
pub fn vector(value: &Json, what: &str) -> Fallible<Vec<f32>> {
    let wrong = || format!("{what} must be an array of numbers");
    value.as_array().ok_or_else(wrong)?.iter().map(|x| x.as_f64().map(|x| x as f32).ok_or_else(wrong)).collect()
}

/// A vector given as base64 (the standard alphabet, padding optional) of little-endian `f32`s:
/// a quarter of the bytes of the same numbers written out in JSON, and no float parsing, for
/// bulk writes and for clients that already hold the floats in memory.
pub fn vector_b64(value: &Json, what: &str) -> Fallible<Vec<f32>> {
    let text = value.as_str().ok_or_else(|| format!("{what} must be a base64 string of little-endian 32-bit floats"))?;
    let bytes = base64(text).ok_or_else(|| format!("{what} isn't base64 (the standard alphabet, A-Z a-z 0-9 + /)"))?;
    if bytes.len() % 4 != 0 {
        return Err(format!("{what} holds {} bytes, not a whole number of 32-bit floats (4 bytes each)", bytes.len()));
    }
    Ok(bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect())
}

/// Decodes standard base64; `None` if it isn't. A dozen lines instead of a dependency.
fn base64(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=');
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let six = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | six as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    // One character left over (6 bits) can't be a byte: the text was cut short.
    if bits >= 6 {
        return None;
    }
    Some(out)
}

/// Takes the vector out of an object that may hold one as "vector" (numbers) or "vector_b64"
/// (base64), not both: for a query, whose other parts are checked against a fixed list.
pub fn take_vector(parts: &mut Map<String, Json>, what: &str) -> Fallible<Option<Vec<f32>>> {
    let numbers = parts.remove("vector").filter(|v| !v.is_null());
    let encoded = parts.remove("vector_b64").filter(|v| !v.is_null());
    match (numbers, encoded) {
        (Some(_), Some(_)) => Err(format!("{what} has both vector and vector_b64; give one")),
        (Some(v), None) => vector(&v, &format!("{what}'s vector")).map(Some),
        (None, Some(v)) => vector_b64(&v, &format!("{what}'s vector_b64")).map(Some),
        (None, None) => Ok(None),
    }
}

/// The named vectors of a document, patch or query (`what`): "vectors" {"name": [numbers]} and
/// "vectors_b64" {"name": "<base64>"}, each field in one of them. The default vector isn't one of
/// them: it is "vector" or "vector_b64", so "" is refused here.
pub fn named_vectors(parts: &Map<String, Json>, what: &str) -> Fallible<Vec<(String, Vec<f32>)>> {
    let mut out: Vec<(String, Vec<f32>)> = Vec::new();
    for (part, encoded) in [("vectors", false), ("vectors_b64", true)] {
        let Some(given) = parts.get(part).filter(|v| !v.is_null()) else { continue };
        let shape = if encoded { "{\"name\": \"<base64>\"}" } else { "{\"name\": [numbers]}" };
        let fields = given.as_object().ok_or_else(|| format!("{what}'s {part} must be an object, {shape}"))?;
        for (name, v) in fields {
            if name.is_empty() {
                let default = if encoded { "vector_b64" } else { "vector" };
                return Err(format!("{what}'s {part} has a vector named \"\": the default vector is {default}, not one of {part}"));
            }
            if out.iter().any(|(n, _)| n == name) {
                return Err(format!("{what} has the vector {name:?} in both vectors and vectors_b64; give one"));
            }
            let field = format!("{what}'s {part} {name:?}");
            out.push((name.clone(), if encoded { vector_b64(v, &field)? } else { vector(v, &field)? }));
        }
    }
    Ok(out)
}

/// The most completions of a last word a query in JSON may ask for (`"typing"`).
pub const MAX_TYPING: usize = 1000;

/// A document; `vector` is its default vector when it isn't in the JSON. Its named vectors are
/// "vectors" and "vectors_b64" (`named_vectors`).
pub fn document(value: &Json, vector: Option<Vec<f32>>) -> Fallible<Document> {
    let fields = object(value, "a document")?;
    let mut doc = Document::new(key(fields.get("key").ok_or("a document needs a key")?)?);
    if fields.contains_key("vector") && fields.contains_key("vector_b64") {
        return Err("a document has both vector and vector_b64; give one".to_string());
    }
    // Inside the document or beside it, not both: which was meant can't be told.
    if vector.is_some() && (fields.contains_key("vector") || fields.contains_key("vector_b64")) {
        return Err("a document's vector is given twice: inside the document and beside it; give one".to_string());
    }
    for (name, part) in fields {
        match name.as_str() {
            "key" => {}
            "version" => doc = doc.version(key(part).map_err(|_| "a document's version must be a non-negative integer".to_string())?),
            "text" => {
                for (field, text) in object(part, "a document's text")? {
                    doc = doc.text(field, text.as_str().ok_or_else(|| format!("the text of {field:?} must be a string"))?);
                }
            }
            "sparse" => {
                for (field, weights) in object(part, "a document's sparse")? {
                    doc = doc.sparse(field, &terms(weights, "a document's sparse terms")?);
                }
            }
            "ints" => {
                for (name, v) in object(part, "a document's ints")? {
                    doc = doc.int(name, v.as_i64().ok_or_else(|| format!("{name:?} must be an integer"))?);
                }
            }
            "floats" => {
                for (name, v) in object(part, "a document's floats")? {
                    doc = doc.float(name, v.as_f64().ok_or_else(|| format!("{name:?} must be a number"))?);
                }
            }
            "strings" => {
                for (name, v) in object(part, "a document's strings")? {
                    doc = doc.string(name, v.as_str().ok_or_else(|| format!("{name:?} must be a string"))?);
                }
            }
            "tags" => {
                for (name, v) in object(part, "a document's tags")? {
                    doc = doc.tags(name, names(Some(v), &format!("the tags {name:?}"))?);
                }
            }
            "vector" => doc = doc.vector(self::vector(part, "a document's vector")?),
            "vector_b64" => doc = doc.vector(vector_b64(part, "a document's vector_b64")?),
            "vectors" | "vectors_b64" => {}
            other => return Err(format!("a document has no part {other:?} (key, version, text, sparse, ints, floats, strings, tags, vector, vector_b64, vectors, vectors_b64)")),
        }
    }
    for (name, v) in named_vectors(fields, "a document")? {
        doc = doc.vector_named(&name, v);
    }
    Ok(match vector {
        Some(v) => doc.vector(v),
        None => doc,
    })
}

/// A patch: the parts of a document that are to change, as a document's but without the key
/// (`version`, `text`, `sparse`, `ints`, `floats`, `strings`, `tags`, `vector` or `vector_b64`,
/// `vectors`, `vectors_b64`), `"remove": [names]` of the text fields, attributes and named
/// vectors to take away, and `"clear_vector": true` to take the default vector away. `vector` is the patch's embedding when it isn't in the JSON. In a
/// namespace with sparse fields, a patch gives each one's terms again or removes it: they aren't
/// kept as they were given.
pub fn patch(value: &Json, vector: Option<Vec<f32>>) -> Fallible<Patch> {
    let fields = object(value, "a patch")?;
    let mut patch = Patch::new();
    if fields.contains_key("vector") && fields.contains_key("vector_b64") {
        return Err("a patch has both vector and vector_b64; give one".to_string());
    }
    if vector.is_some() && (fields.contains_key("vector") || fields.contains_key("vector_b64")) {
        return Err("a patch's vector is given twice: inside the patch and beside it; give one".to_string());
    }
    let clear = match fields.get("clear_vector") {
        None | Some(Json::Null) => false,
        Some(Json::Bool(b)) => *b,
        Some(_) => return Err("a patch's clear_vector must be true or false".to_string()),
    };
    if clear && (vector.is_some() || fields.contains_key("vector") || fields.contains_key("vector_b64")) {
        return Err("a patch both gives a vector and clears it (clear_vector); give one".to_string());
    }
    if clear {
        patch = patch.clear_vector();
    }
    for (name, part) in fields {
        match name.as_str() {
            "version" => patch = patch.version(key(part).map_err(|_| "a patch's version must be a non-negative integer".to_string())?),
            "text" => {
                for (field, text) in object(part, "a patch's text")? {
                    patch = patch.text(field, text.as_str().ok_or_else(|| format!("the text of {field:?} must be a string"))?);
                }
            }
            "sparse" => {
                for (field, weights) in object(part, "a patch's sparse")? {
                    patch = patch.sparse(field, &terms(weights, "a patch's sparse terms")?);
                }
            }
            "ints" => {
                for (name, v) in object(part, "a patch's ints")? {
                    patch = patch.int(name, v.as_i64().ok_or_else(|| format!("{name:?} must be an integer"))?);
                }
            }
            "floats" => {
                for (name, v) in object(part, "a patch's floats")? {
                    patch = patch.float(name, v.as_f64().ok_or_else(|| format!("{name:?} must be a number"))?);
                }
            }
            "strings" => {
                for (name, v) in object(part, "a patch's strings")? {
                    patch = patch.string(name, v.as_str().ok_or_else(|| format!("{name:?} must be a string"))?);
                }
            }
            "tags" => {
                for (name, v) in object(part, "a patch's tags")? {
                    patch = patch.tags(name, names(Some(v), &format!("the tags {name:?}"))?);
                }
            }
            "vector" => patch = patch.vector(self::vector(part, "a patch's vector")?),
            "vector_b64" => patch = patch.vector(vector_b64(part, "a patch's vector_b64")?),
            "vectors" | "vectors_b64" => {}
            "remove" => {
                for name in names(Some(part), "a patch's remove")? {
                    patch = patch.remove(&name);
                }
            }
            "clear_vector" => {}
            other => return Err(format!("a patch has no part {other:?} (version, text, sparse, ints, floats, strings, tags, vector, vector_b64, vectors, vectors_b64, remove, clear_vector)")),
        }
    }
    for (name, v) in named_vectors(fields, "a patch")? {
        patch = patch.vector_named(&name, v);
    }
    Ok(match vector {
        Some(v) => patch.vector(v),
        None => patch,
    })
}

/// A batch of changes: an array of documents and of {"delete": key}.
pub fn changes(value: &Json) -> Fallible<Vec<Change>> {
    value
        .as_array()
        .ok_or("the changes must be an array")?
        .iter()
        .map(|c| match c.get("delete") {
            Some(k) if c.as_object().is_some_and(|o| o.len() == 1) => key(k).map(Change::Delete),
            _ => document(c, None).map(Change::Put),
        })
        .collect()
}

pub fn scalar(value: &Json) -> Fallible<Value> {
    match value {
        Json::String(s) => Ok(Value::Str(s.clone())),
        // A whole number is an integer, any other a float (either finds the other's column).
        Json::Number(n) => n.as_i64().map(Value::Int).or_else(|| n.as_f64().map(Value::Float)).ok_or_else(|| format!("{n} isn't a number an attribute can hold")),
        other => Err(format!("an attribute's value must be a number or a string, not {other}")),
    }
}

pub fn filter(value: &Json) -> Fallible<Filter> {
    let parts = object(value, "a filter")?;
    let (op, arg) = parts.iter().next().filter(|_| parts.len() == 1).ok_or("a filter is an object with one of eq, ne, in, gt, gte, lt, lte, range, prefix, contains, glob, iglob, has_all, exists, and, or, not")?;
    // [name, ...]: the attribute and the rest.
    let named = |n: usize| -> Fallible<(String, &[Json])> {
        let a = arg.as_array().filter(|a| a.len() == n).ok_or_else(|| format!("{op} takes [name{}]", if n == 3 { ", min, max" } else { ", value" }))?;
        Ok((a[0].as_str().ok_or_else(|| format!("{op}: the attribute's name must be a string"))?.to_string(), &a[1..]))
    };
    let string = |v: &Json| v.as_str().map(str::to_string).ok_or_else(|| format!("{op} takes a string"));
    let number = |v: &Json| -> Fallible<Number> {
        match v {
            Json::Number(n) => n.as_i64().map(Number::Int).or_else(|| n.as_f64().map(Number::Float)).ok_or_else(|| format!("{op} takes a number")),
            _ => Err(format!("{op} takes a number")),
        }
    };
    let list = || -> Fallible<Vec<Filter>> { arg.as_array().ok_or_else(|| format!("{op} takes an array of filters"))?.iter().map(filter).collect() };
    let whole = |v: &Json| v.is_null() || v.as_i64().is_some();
    let end = |v: &Json| -> Fallible<Option<i64>> { if v.is_null() { Ok(None) } else { v.as_i64().map(Some).ok_or_else(|| "a range's ends must be numbers or null".to_string()) } };
    let float_end = |v: &Json| -> Fallible<Option<f64>> { if v.is_null() { Ok(None) } else { v.as_f64().map(Some).ok_or_else(|| "a range's ends must be numbers or null".to_string()) } };
    Ok(match op.as_str() {
        "eq" => {
            let (name, rest) = named(2)?;
            Filter::Eq(name, scalar(&rest[0])?)
        }
        "ne" => {
            let (name, rest) = named(2)?;
            Filter::Not(Box::new(Filter::Eq(name, scalar(&rest[0])?)))
        }
        "in" => {
            let (name, rest) = named(2)?;
            Filter::In(name, rest[0].as_array().ok_or("in takes [name, [values]]")?.iter().map(scalar).collect::<Fallible<_>>()?)
        }
        "gt" => {
            let (name, rest) = named(2)?;
            hinny::attr(&name).gt(number(&rest[0])?)
        }
        "gte" => {
            let (name, rest) = named(2)?;
            hinny::attr(&name).gte(number(&rest[0])?)
        }
        "lt" => {
            let (name, rest) = named(2)?;
            hinny::attr(&name).lt(number(&rest[0])?)
        }
        "lte" => {
            let (name, rest) = named(2)?;
            hinny::attr(&name).lte(number(&rest[0])?)
        }
        "range" => {
            let (name, rest) = named(3)?;
            match whole(&rest[0]) && whole(&rest[1]) {
                true => Filter::Range(name, end(&rest[0])?, end(&rest[1])?),
                false => Filter::FloatRange(name, float_end(&rest[0])?, float_end(&rest[1])?),
            }
        }
        "prefix" => {
            let (name, rest) = named(2)?;
            Filter::Prefix(name, string(&rest[0])?)
        }
        "contains" => {
            let (name, rest) = named(2)?;
            Filter::Contains(name, string(&rest[0])?)
        }
        "glob" | "iglob" => {
            let (name, rest) = named(2)?;
            Filter::Glob(name, string(&rest[0])?, op == "iglob")
        }
        "has_all" => {
            let (name, rest) = named(2)?;
            hinny::attr(&name).has_all(names(Some(&rest[0]), "has_all's tags")?)
        }
        "exists" => Filter::Exists(string(arg)?),
        "and" => Filter::And(list()?),
        "or" => Filter::Or(list()?),
        "not" => Filter::Not(Box::new(filter(arg)?)),
        other => return Err(format!("no filter {other:?} (eq, ne, in, gt, gte, lt, lte, range, prefix, contains, glob, iglob, has_all, exists, and, or, not)")),
    })
}

/// A query on `ns`, built from its JSON; `vector` is the query's default vector. A default vector
/// inside the JSON isn't one of its parts here: a caller that allows one takes it out first
/// (`take_vector`). Named vector fields' query vectors are "vectors" and "vectors_b64"
/// (`named_vectors`), and "vector_weights" {"name": weight} weighs the fields searched ("" the
/// default vector).
pub fn query<'a>(ns: &'a Namespace, value: &Json, vector: Option<Vec<f32>>) -> Fallible<Query<'a>> {
    query_with_scores(ns, value, vector).map(|(query, _)| query)
}

/// Builds a query and reports whether its results should include per-field vector scores.
pub fn query_with_scores<'a>(ns: &'a Namespace, value: &Json, vector: Option<Vec<f32>>) -> Fallible<(Query<'a>, bool)> {
    let parts = object(value, "the query")?;
    let mut q = ns.query();
    let number = |name: &str| -> Fallible<Option<f64>> { parts.get(name).filter(|v| !v.is_null()).map(|v| v.as_f64().ok_or_else(|| format!("the query's {name} must be a number"))).transpose() };
    let count = |name: &str| -> Fallible<Option<usize>> { parts.get(name).filter(|v| !v.is_null()).map(|v| v.as_u64().map(|n| n as usize).ok_or_else(|| format!("the query's {name} must be a non-negative integer"))).transpose() };
    let flag = |name: &str| -> Fallible<Option<bool>> { parts.get(name).filter(|v| !v.is_null()).map(|v| v.as_bool().ok_or_else(|| format!("the query's {name} must be true or false"))).transpose() };
    for name in parts.keys() {
        if !["text", "sparse", "filter", "limit", "offset", "all_words", "typing", "order_by", "fusion", "text_weight", "with_text", "snippet", "nprobe", "timeout_ms", "text_candidates", "vector_candidates", "sparse_candidates", "vectors", "vectors_b64", "vector_weights"].contains(&name.as_str()) {
            return Err(format!("a query has no part {name:?}"));
        }
    }
    if let Some(t) = parts.get("text").filter(|v| !v.is_null()) {
        q = q.text(t.as_str().ok_or("the query's text must be a string")?);
    }
    if let Some(s) = parts.get("sparse").filter(|v| !v.is_null()) {
        for (field, weights) in object(s, "the query's sparse")? {
            q = q.sparse(field, terms(weights, "the query's sparse terms")?);
        }
    }
    if let Some(v) = vector {
        q = q.vector(v);
    }
    let named = named_vectors(parts, "the query")?;
    let include_vector_scores = !named.is_empty();
    for (name, v) in named {
        q = q.vector_named(&name, v);
    }
    if let Some(w) = parts.get("vector_weights").filter(|v| !v.is_null()) {
        for (name, weight) in object(w, "the query's vector_weights")? {
            q = q.vector_weight(name, weight.as_f64().ok_or_else(|| format!("the query's vector_weights: the weight of {name:?} must be a number"))? as f32);
        }
    }
    if let Some(f) = parts.get("filter").filter(|v| !v.is_null()) {
        q = q.filter(filter(f)?);
    }
    if let Some(n) = count("limit")? {
        q = q.limit(n);
    }
    if let Some(n) = count("offset")? {
        q = q.offset(n);
    }
    if flag("all_words")? == Some(true) {
        q = q.all_words();
    }
    if let Some(n) = count("typing")? {
        // Every completion is another word searched for: a few dozen serve a search box, and
        // a number without end would let one request ask for every word that starts with a letter.
        if n > MAX_TYPING {
            return Err(format!("the query's typing is {n}; at most {MAX_TYPING} (it is how many completions of the last word are searched for)"));
        }
        q = q.typing(n);
    }
    if let Some(o) = parts.get("order_by").filter(|v| !v.is_null()) {
        let o = object(o, "the query's order_by")?;
        q = q.order_by(o.get("attribute").and_then(Json::as_str).ok_or("order_by needs an attribute")?, o.get("descending").and_then(Json::as_bool).unwrap_or(false));
    }
    match parts.get("fusion").filter(|v| !v.is_null()).map(|f| f.as_str()) {
        None => {}
        Some(Some("convex")) => {}
        Some(Some("rrf")) => q = q.fusion(Fusion::Rrf { k: 60.0 }),
        Some(_) => return Err("the query's fusion must be \"convex\" or \"rrf\"".to_string()),
    }
    if let Some(w) = number("text_weight")? {
        q = q.text_weight(w as f32);
    }
    if let Some(t) = flag("with_text")? {
        q = q.with_text(t);
    }
    if let Some(n) = count("snippet")? {
        q = q.snippet(n);
    }
    if let Some(n) = count("nprobe")? {
        q = q.nprobe(n);
    }
    let (t, v) = (count("text_candidates")?, count("vector_candidates")?);
    if t.is_some() || v.is_some() {
        q = q.candidates(t.unwrap_or(0), v.unwrap_or(0));
    }
    if let Some(n) = count("sparse_candidates")? {
        q = q.sparse_candidates(n);
    }
    if let Some(ms) = number("timeout_ms")? {
        q = q.deadline(std::time::Duration::from_secs_f64(ms.max(0.0) / 1000.0));
    }
    Ok((q, include_vector_scores))
}

// MARK: JSON out

/// A schema in the form `schema` reads, so what comes out goes back in. Sparse fields before
/// the last text field are written inline to preserve their order. A language's analyzer is written as its name,
/// which reads back with its stopwords (`Analyzer::language`). A vector compared by cosine is
/// its number of dimensions; by another metric, {"dimensions", "metric"}. Named vector fields
/// are "vectors", an array in the index's order of {"name", "dimensions"} and "metric" unless it
/// is cosine (only when there are some, so a schema without them comes out as it always did); a
/// default vector after a named one has its place there too, as an entry named "".
pub fn schema_json(schema: &Schema) -> Json {
    let mut text = Vec::new();
    let mut sparse = Vec::new();
    let last_text = (0..schema.text.len()).rfind(|&i| !schema.analysis.get(i).copied().unwrap_or_default().sparse);
    for (i, (name, boost)) in schema.text.iter().enumerate() {
        let analyzer = schema.analysis.get(i).copied().unwrap_or_default();
        if analyzer.sparse {
            if last_text.is_some_and(|last| i < last) {
                text.push(json!({"name": name, "sparse": true}));
            } else {
                sparse.push(json!(name));
            }
            continue;
        }
        let mut field = Map::new();
        field.insert("name".into(), json!(name));
        field.insert("boost".into(), json!(boost));
        if let Some(language) = analyzer.language {
            field.insert("language".into(), json!(language.name()));
            if !analyzer.stopwords {
                field.insert("stopwords".into(), json!(false));
            }
        }
        text.push(Json::Object(field));
    }
    let of = |kind: Kind| -> Vec<&str> { schema.attrs.iter().filter(|(_, k)| *k == kind).map(|(n, _)| n.as_str()).collect() };
    let vector = match schema.vector {
        Some(d) if schema.metric != Metric::Cosine => json!({"dimensions": d, "metric": schema.metric.name()}),
        d => json!(d),
    };
    let mut out = json!({
        "text": text,
        "sparse": sparse,
        "ints": of(Kind::Int),
        "floats": of(Kind::Float),
        "strings": of(Kind::Str),
        "tags": of(Kind::Tags),
        "vector": vector,
        "store_text": schema.store_text,
    });
    if schema.vectors.iter().any(|f| !f.name.is_empty()) {
        // The default vector reads back first unless its place is written.
        let placed = schema.vectors.iter().position(|f| f.name.is_empty()).is_some_and(|i| i > 0);
        let fields: Vec<Json> = schema
            .vectors
            .iter()
            .filter(|f| placed || !f.name.is_empty())
            .map(|f| {
                let mut field = json!({"name": f.name, "dimensions": f.dims});
                if f.metric != Metric::Cosine {
                    field["metric"] = json!(f.metric.name());
                }
                field
            })
            .collect();
        out["vectors"] = Json::Array(fields);
    }
    out
}

pub fn attribute_json(value: &Value) -> Json {
    match value {
        Value::Int(i) => json!(i),
        Value::Str(s) => json!(s),
        // (An infinity has no JSON: null.)
        Value::Float(x) => json!(x),
        Value::Tags(tags) => json!(tags),
    }
}

pub fn attributes(pairs: &[(String, Value)]) -> Json {
    Json::Object(pairs.iter().map(|(n, v)| (n.clone(), attribute_json(v))).collect())
}

pub fn texts(pairs: &[(String, String)]) -> Json {
    Json::Object(pairs.iter().map(|(n, t)| (n.clone(), json!(t))).collect())
}

/// A stored document, {"attributes": {..}, "text": {..}}, as `hinny_get` returns it.
pub fn stored(attrs: &[(String, Value)], text: &[(String, String)]) -> Json {
    json!({"attributes": attributes(attrs), "text": texts(text)})
}

/// A document whole, as `hinny_document` returns it: {"key", "version", "attributes", "text"},
/// "vector" when it has a default vector, and "vectors" {"name": [numbers]} when it has named ones.
pub fn stored_document(doc: &StoredDocument) -> Json {
    let mut out = Map::new();
    out.insert("key".into(), json!(doc.key));
    out.insert("version".into(), json!(doc.version));
    out.insert("attributes".into(), attributes(&doc.attributes));
    out.insert("text".into(), texts(&doc.text));
    if let Some(v) = &doc.vector {
        out.insert("vector".into(), json!(v));
    }
    if !doc.vectors.is_empty() {
        out.insert("vectors".into(), Json::Object(doc.vectors.iter().map(|(n, v)| (n.clone(), json!(v))).collect()));
    }
    Json::Object(out)
}

/// Whether by-field results are worth writing beside the single ones: more than one field, or a
/// named one (a namespace with only the default vector answers as it always did).
fn by_field<T>(fields: &[(String, T)]) -> bool {
    fields.len() > 1 || fields.iter().any(|(n, _)| !n.is_empty())
}

fn snippet(field: &str, snippet: &Snippet) -> Json {
    let highlights: Vec<Json> = snippet.highlights.iter().map(|r| json!([r.start, r.end])).collect();
    json!({"field": field, "text": snippet.text, "highlights": highlights})
}

pub fn hit(h: &Hit) -> Json {
    hit_with_scores(h, by_field(&h.vector_scores))
}

fn hit_with_scores(h: &Hit, include_vector_scores: bool) -> Json {
    let mut out = Map::new();
    out.insert("key".into(), json!(h.key));
    out.insert("score".into(), json!(h.score));
    if let Some(s) = h.text_score {
        out.insert("text_score".into(), json!(s));
    }
    if let Some(s) = h.vector_score {
        out.insert("vector_score".into(), json!(s));
    }
    if include_vector_scores && !h.vector_scores.is_empty() {
        out.insert("vector_scores".into(), Json::Object(h.vector_scores.iter().map(|(n, s)| (n.clone(), json!(s))).collect()));
    }
    out.insert("attributes".into(), attributes(&h.attributes));
    if !h.text.is_empty() {
        out.insert("text".into(), texts(&h.text));
    }
    if let Some((field, s)) = &h.snippet {
        out.insert("snippet".into(), snippet(field, s));
    }
    Json::Object(out)
}

pub fn hits(hits: &[Hit]) -> Json {
    hits_with_scores(hits, hits.iter().any(|h| by_field(&h.vector_scores)))
}

pub fn hits_with_scores(hits: &[Hit], include_vector_scores: bool) -> Json {
    Json::Array(hits.iter().map(|h| hit_with_scores(h, include_vector_scores)).collect())
}

/// `explain`'s answer: `{"hits": [...], "fusion": ...}` (null when nothing was fused). A query
/// that searched named vector fields has each field's retriever in `fusion.vectors`, by name
/// ("" the default vector).
pub fn explained(hits: &[Hit], stats: Option<FusionStats>) -> Json {
    let include_vector_scores = stats.as_ref().is_some_and(|s| by_field(&s.vectors)) || hits.iter().any(|h| by_field(&h.vector_scores));
    explained_with_scores(hits, stats, include_vector_scores)
}

pub fn explained_with_scores(hits: &[Hit], stats: Option<FusionStats>, include_vector_scores: bool) -> Json {
    let fusion = stats.map(|s| {
        let part = |r: &hinny::Retrieved| json!({"depth": r.depth, "found": r.found, "scores": r.scores.map(|(lo, hi)| json!([lo, hi]))});
        let mut out = json!({"lexical": part(&s.lexical), "vector": part(&s.vector), "both": s.both, "fused": s.fused});
        if by_field(&s.vectors) {
            out["vectors"] = Json::Object(s.vectors.iter().map(|(n, r)| (n.clone(), part(r))).collect());
        }
        out
    });
    json!({"hits": hits_with_scores(hits, include_vector_scores), "fusion": fusion})
}

/// `versions`'s answer: `{"<key>": version}` (keys as strings so 64-bit keys never lose precision).
pub fn versions(versions: &HashMap<u64, u64>) -> Json {
    let mut pairs: Vec<(u64, u64)> = versions.iter().map(|(&k, &v)| (k, v)).collect();
    pairs.sort_unstable();
    Json::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), json!(v))).collect())
}

/// `count_by`'s answer: [[value, count]], the most frequent first.
pub fn counts(counts: &[(Value, u64)]) -> Json {
    Json::Array(counts.iter().map(|(value, n)| json!([attribute_json(value), n])).collect())
}

/// A namespace's statistics. With named vector fields (or more than one), "vector_fields" has
/// each field's generations and clusters, in the index's order.
pub fn stats(s: &Stats) -> Json {
    let mut out = json!({
        "documents": s.passages - s.deleted,
        "segments": s.segments,
        "in_memory": s.memory,
        "merging": s.merging,
        "flushing": s.flushing,
        "memtable_bytes": s.memtable_bytes,
        "log_bytes": s.log_bytes,
        "pinned_segments": s.pinned_segments,
        "pinned_bytes": s.pinned_bytes,
        "vector_caches": s.vector_caches,
        "vector_cache_bytes": s.vector_cache_bytes,
        "kept_filters": s.kept_filters,
        "kept_filter_bytes": s.kept_filter_bytes,
        "vector_generations": s.vector_generations,
        "vector_clusters": s.vector_clusters,
    });
    if s.vector_fields.len() > 1 || s.vector_fields.iter().any(|f| !f.name.is_empty()) {
        let fields: Vec<Json> = s.vector_fields.iter().map(|f| json!({"name": f.name, "dimensions": f.dims, "metric": f.metric.name(), "generations": f.generations, "clusters": f.clusters})).collect();
        out["vector_fields"] = Json::Array(fields);
    }
    out
}

pub fn verified(v: &Verified) -> Json {
    json!({"segments": v.segments, "unchecked_segments": v.unchecked_segments, "text_files": v.blobs})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(bytes: &[u8]) -> String {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let n = chunk.iter().enumerate().fold(0u32, |n, (i, b)| n | (*b as u32) << (16 - 8 * i));
            for i in 0..=chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        while !out.len().is_multiple_of(4) {
            out.push('=');
        }
        out
    }

    #[test]
    fn base64_round_trips_every_length() {
        for len in 0..20u8 {
            let bytes: Vec<u8> = (0..len).map(|i| i.wrapping_mul(37).wrapping_add(250)).collect();
            let text = b64(&bytes);
            assert_eq!(base64(&text).unwrap(), bytes, "{text}");
            assert_eq!(base64(text.trim_end_matches('=')).unwrap(), bytes, "without padding");
        }
        assert_eq!(base64("AAAA").unwrap(), [0, 0, 0]);
        assert!(base64("A").is_none(), "one character is six bits, not a byte");
        assert!(base64("AA-A").is_none(), "the URL-safe alphabet isn't this one");
    }

    #[test]
    fn vector_b64_reads_little_endian_floats() {
        let v = [1.0f32, -0.5, 3.25];
        let bytes: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        assert_eq!(vector_b64(&json!(b64(&bytes)), "v").unwrap(), v);
        assert!(vector_b64(&json!(b64(&bytes[..5])), "v").unwrap_err().contains("5 bytes"));
        assert!(vector_b64(&json!([1.0]), "v").unwrap_err().contains("base64 string"));
    }

    #[test]
    fn take_vector_takes_either_form_not_both() {
        let bytes: Vec<u8> = [0.5f32, 0.25].iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut parts = object(&json!({"text": "x", "vector": [0.5, 0.25]}), "q").unwrap().clone();
        assert_eq!(take_vector(&mut parts, "the query").unwrap(), Some(vec![0.5, 0.25]));
        assert!(!parts.contains_key("vector"));
        let mut parts = object(&json!({"vector_b64": b64(&bytes)}), "q").unwrap().clone();
        assert_eq!(take_vector(&mut parts, "the query").unwrap(), Some(vec![0.5, 0.25]));
        let mut parts = object(&json!({"vector": [1.0], "vector_b64": "AAAAAA=="}), "q").unwrap().clone();
        assert!(take_vector(&mut parts, "the query").unwrap_err().contains("both"));
    }

    #[test]
    fn patches_read_the_parts_of_a_document_but_the_key() {
        let given = json!({"version": 3, "text": {"body": "new"}, "sparse": {"terms": {"lease": 1.4}}, "ints": {"year": 2026}, "floats": {"score": 0.5}, "strings": {"kind": "pdf"}, "tags": {"labels": ["a"]}, "vector": [1.0, 0.0], "remove": ["old"]});
        assert!(patch(&given, None).is_ok());
        let bytes: Vec<u8> = [0.5f32, 0.25].iter().flat_map(|x| x.to_le_bytes()).collect();
        assert!(patch(&json!({"vector_b64": b64(&bytes)}), None).is_ok());
        assert!(patch(&json!({}), Some(vec![1.0])).is_ok(), "the vector may come beside it");
        assert!(patch(&json!({"vector": [1.0], "vector_b64": "AAAAAA=="}), None).unwrap_err().contains("both"));
        let m = patch(&json!({"key": 1}), None).unwrap_err();
        assert!(m.contains("no part \"key\"") && m.contains("remove"), "{m}");
        assert!(patch(&json!({"remove": "old"}), None).unwrap_err().contains("array of names"));
        assert!(patch(&json!({"ints": {"year": "x"}}), None).unwrap_err().contains("integer"));
        assert!(patch(&json!([1]), None).unwrap_err().contains("object"));
    }

    #[test]
    fn schemas_come_out_as_they_go_in() {
        let given = json!({"text": [{"name": "title", "boost": 2.0}, {"name": "body", "boost": 1.0, "language": "english"}], "sparse": ["terms"], "ints": ["year"], "floats": ["score"], "strings": ["kind"], "tags": ["labels"], "vector": 3, "store_text": false});
        let schema = schema_from(&given).unwrap();
        assert_eq!(schema_json(&schema), given);
        assert_eq!(schema_json(&schema_from(&schema_json(&schema)).unwrap()), given);
        let bare = schema_json(&Schema::new());
        assert_eq!(bare["vector"], Json::Null);
        assert_eq!(bare["store_text"], json!(true));
    }

    #[test]
    fn a_vector_names_its_metric_unless_it_is_cosine() {
        assert_eq!(schema_from(&json!({"vector": 3})).unwrap().metric, Metric::Cosine);
        for metric in [Metric::Cosine, Metric::Euclidean, Metric::Dot] {
            let given = json!({"vector": {"dimensions": 3, "metric": metric.name()}});
            let schema = schema_from(&given).unwrap();
            assert_eq!((schema.vector, schema.metric), (Some(3), metric));
            let out = schema_json(&schema);
            // Cosine comes out as the number it always was.
            let want = if metric == Metric::Cosine { json!(3) } else { given["vector"].clone() };
            assert_eq!(out["vector"], want, "{}", metric.name());
            assert_eq!(schema_from(&out).unwrap(), schema, "{} goes back in", metric.name());
        }
        assert_eq!(schema_from(&json!({"vector": {"dimensions": 3}})).unwrap().metric, Metric::Cosine);
        let m = schema_from(&json!({"vector": {"dimensions": 3, "metric": "manhattan"}})).unwrap_err();
        assert!(m.contains("\"manhattan\"") && m.contains("cosine, euclidean, dot"), "{m}");
        assert!(schema_from(&json!({"vector": {"metric": "dot"}})).unwrap_err().contains("number of dimensions"));
        assert!(schema_from(&json!({"vector": {"dimensions": 0, "metric": "dot"}})).unwrap_err().contains("number of dimensions"));
        assert!(schema_from(&json!({"vector": {"dimensions": 3, "metric": 1}})).unwrap_err().contains("must be a name"));
        assert!(schema_from(&json!({"vector": {"dims": 3}})).unwrap_err().contains("no part \"dims\""));
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("hinny-json-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    /// Three vectors against the query [1, 0]: by cosine the short one in the query's direction
    /// is first and [3, 1] second; by Euclidean distance [1, 1] is nearer than [3, 1]; by dot
    /// product the long [3, 1] is first and the short one last.
    #[test]
    fn a_namespace_ranks_by_its_metric() {
        let dir = scratch("metrics");
        let db = hinny::Database::open(&dir).unwrap();
        let vectors = [(1u64, [0.5f32, 0.0]), (2, [3.0, 1.0]), (3, [1.0, 1.0])];
        let cases = [("cosine", [(1u64, 1.0f32), (2, 0.948_683), (3, std::f32::consts::FRAC_1_SQRT_2)]), ("euclidean", [(1, -0.25), (3, -1.0), (2, -5.0)]), ("dot", [(2, 3.0), (3, 1.0), (1, 0.5)])];
        for (metric, want) in cases {
            let ns = db.namespace(metric, schema_from(&json!({"vector": {"dimensions": 2, "metric": metric}})).unwrap()).unwrap();
            for (key, v) in vectors {
                ns.upsert(document(&json!({"key": key, "vector": v}), None).unwrap()).unwrap();
            }
            let hits = query(&ns, &json!({}), Some(vec![1.0, 0.0])).unwrap().run().unwrap();
            let got: Vec<(u64, f32)> = hits.iter().map(|h| (h.key, h.score)).collect();
            assert_eq!(got.len(), 3, "{metric}");
            for ((gk, gs), (wk, ws)) in got.iter().zip(want) {
                assert_eq!(*gk, wk, "{metric}: {got:?}");
                assert!((gs - ws).abs() < 1e-4, "{metric}: {got:?}");
            }
            assert_eq!(schema_json(ns.schema())["vector"], if metric == "cosine" { json!(2) } else { json!({"dimensions": 2, "metric": metric}) });
            drop(ns);
            let other = if metric == "dot" { "euclidean" } else { "dot" };
            let m = db.namespace(metric, schema_from(&json!({"vector": {"dimensions": 2, "metric": other}})).unwrap()).err().unwrap().to_string();
            assert!(m.contains("another schema"), "{metric} reopened as {other}: {m}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn patches_give_sparse_terms_as_a_document_does() {
        assert!(patch(&json!({"sparse": {"terms": {"lease": 1.4}}}), None).is_ok());
        assert!(patch(&json!({"sparse": {"terms": {"lease": "x"}}}), None).unwrap_err().contains("must be a number"));
        assert!(patch(&json!({"sparse": ["lease"]}), None).unwrap_err().contains("object"));
        let dir = scratch("sparse-patch");
        let db = hinny::Database::open(&dir).unwrap();
        let ns = db.namespace("docs", schema_from(&json!({"text": ["body"], "sparse": ["terms"], "ints": ["year"]})).unwrap()).unwrap();
        ns.upsert(document(&json!({"key": 1, "text": {"body": "the lease"}, "sparse": {"terms": {"lease": 1.4}}, "ints": {"year": 2025}}), None).unwrap()).unwrap();
        let m = ns.patch(1, &patch(&json!({"ints": {"year": 2026}}), None).unwrap()).unwrap_err().to_string();
        assert!(m.contains("sparse"), "{m}");
        assert!(ns.patch(1, &patch(&json!({"ints": {"year": 2026}, "sparse": {"terms": {"lease": 1.4}}}), None).unwrap()).unwrap());
        assert_eq!(ns.get(1).unwrap().iter().find(|(n, _)| n == "year").map(|(_, v)| v.clone()), Some(Value::Int(2026)));
        let found = |ns: &Namespace| query(ns, &json!({"sparse": {"terms": {"lease": 1.0}}}), None).unwrap().run().unwrap().iter().map(|h| h.key).collect::<Vec<u64>>();
        assert_eq!(found(&ns), [1], "the terms are still there");
        assert!(ns.patch(1, &patch(&json!({"ints": {"year": 2027}, "remove": ["terms"]}), None).unwrap()).unwrap());
        assert_eq!(found(&ns), Vec::<u64>::new(), "removed");
        drop(ns);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn glob_and_iglob_take_a_name_and_a_pattern() {
        assert_eq!(filter(&json!({"glob": ["path", "/home/*/taxes/*.pdf"]})).unwrap(), Filter::Glob("path".into(), "/home/*/taxes/*.pdf".into(), false));
        assert_eq!(filter(&json!({"iglob": ["path", "*.PDF"]})).unwrap(), Filter::Glob("path".into(), "*.PDF".into(), true));
        assert_eq!(filter(&json!({"not": {"glob": ["path", "a?c"]}})).unwrap(), Filter::Not(Box::new(Filter::Glob("path".into(), "a?c".into(), false))));
        assert!(filter(&json!({"glob": ["path", 1]})).unwrap_err().contains("takes a string"));
        assert!(filter(&json!({"iglob": "path"})).unwrap_err().contains("takes [name, value]"));
        let m = filter(&json!({"like": ["path", "a"]})).unwrap_err();
        assert!(m.contains("glob") && m.contains("iglob"), "{m}");
    }

    #[test]
    fn stopwords_false_new_filters_string_versions_and_dual_patch_vector() {
        // Schema with stopwords: false round-trips losslessly.
        let s_json = json!({"text": [{"name": "body", "boost": 1.0, "language": "english", "stopwords": false}], "ints": ["year"], "floats": ["score"], "tags": ["labels"]});
        let s = schema_from(&s_json).unwrap();
        assert!(!s.analysis[0].stopwords);
        let out = schema_json(&s);
        assert_eq!(out["text"][0]["stopwords"], json!(false));
        assert_eq!(schema_from(&out).unwrap(), s);
        assert!(schema_from(&json!({"text": [{"name": "body", "unknown": 1}]})).is_err());

        // String version on document and patch, and dual vector rejection on patch.
        assert!(document(&json!({"key": "1", "version": "18446744073709551615"}), None).is_ok());
        assert!(patch(&json!({"version": "42"}), None).is_ok());
        assert!(patch(&json!({"vector": [1.0]}), Some(vec![1.0])).unwrap_err().contains("given twice"));

        // New filters: ne, gt, gte, lt, lte, has_all.
        assert_eq!(filter(&json!({"ne": ["year", 2025]})).unwrap(), hinny::attr("year").ne(2025i64));
        assert_eq!(filter(&json!({"gt": ["score", 0.5]})).unwrap(), hinny::attr("score").gt(0.5f64));
        assert_eq!(filter(&json!({"gte": ["year", 2020]})).unwrap(), hinny::attr("year").gte(2020i64));
        assert_eq!(filter(&json!({"lt": ["score", 1.0]})).unwrap(), hinny::attr("score").lt(1.0f64));
        assert_eq!(filter(&json!({"lte": ["year", 2025]})).unwrap(), hinny::attr("year").lte(2025i64));
        assert_eq!(filter(&json!({"has_all": ["labels", ["a", "b"]]})).unwrap(), hinny::attr("labels").has_all(["a", "b"]));

        // Extended stats keys and versions helper.
        let st = stats(&Stats::default());
        for k in ["vector_caches", "vector_cache_bytes", "kept_filters", "kept_filter_bytes", "vector_generations", "vector_clusters"] {
            assert!(st.get(k).is_some(), "missing stats key {k}");
        }
        let mut vs = HashMap::new();
        vs.insert(1u64, 7u64);
        vs.insert(2u64, 9u64);
        assert_eq!(versions(&vs), json!({"1": 7, "2": 9}));
    }

    #[test]
    fn offsets_page_documents_cleared_vectors_and_whole() {
        let dir = scratch("offset-document");
        let db = hinny::Database::open(&dir).unwrap();
        let ns = db.namespace("docs", schema_from(&json!({"text": ["body"], "ints": ["year"], "vector": 2})).unwrap()).unwrap();
        for key in 1..=6u64 {
            ns.upsert(document(&json!({"key": key, "version": key * 10, "text": {"body": "the lease"}, "ints": {"year": 2020 + key}, "vector": [1.0, key as f32]}), None).unwrap()).unwrap();
        }
        let keys = |q: Json| -> Vec<u64> { query(&ns, &q, None).unwrap().run().unwrap().iter().map(|h| h.key).collect() };
        let order = json!({"attribute": "year", "descending": true});
        assert_eq!(keys(json!({"order_by": order, "limit": 6})), [6, 5, 4, 3, 2, 1]);
        assert_eq!(keys(json!({"order_by": order, "offset": 2, "limit": 3})), [4, 3, 2]);
        assert_eq!(keys(json!({"text": "lease", "offset": 4, "limit": 10})).len(), 2);
        assert_eq!(keys(json!({"text": "lease", "offset": null})).len(), 6);
        assert!(query(&ns, &json!({"offset": -1}), None).err().unwrap().contains("non-negative integer"));
        assert!(query(&ns, &json!({"offset": "2"}), None).err().unwrap().contains("offset"));

        // A document whole: the vector only when it has one.
        let whole = stored_document(&ns.document(2).unwrap());
        assert_eq!((&whole["key"], &whole["version"], &whole["attributes"], &whole["text"]), (&json!(2), &json!(20), &json!({"year": 2022}), &json!({"body": "the lease"})));
        assert_eq!(whole["vector"].as_array().unwrap().len(), 2);

        // clear_vector: on its own, never with a vector given.
        assert!(ns.patch(2, &patch(&json!({"clear_vector": true}), None).unwrap()).unwrap());
        let whole = stored_document(&ns.document(2).unwrap());
        assert!(whole.get("vector").is_none(), "{whole}");
        assert_eq!(whole["attributes"], json!({"year": 2022}));
        assert!(!query(&ns, &json!({"limit": 10}), Some(vec![1.0, 2.0])).unwrap().run().unwrap().iter().any(|h| h.key == 2));
        assert!(patch(&json!({"clear_vector": false, "vector": [1.0, 0.0]}), None).is_ok());
        assert!(patch(&json!({"clear_vector": null}), None).is_ok());
        assert!(patch(&json!({"clear_vector": true, "vector": [1.0, 0.0]}), None).unwrap_err().contains("clears it"));
        assert!(patch(&json!({"clear_vector": true, "vector_b64": "AAAAAA=="}), None).unwrap_err().contains("clears it"));
        assert!(patch(&json!({"clear_vector": true}), Some(vec![1.0, 0.0])).unwrap_err().contains("clears it"));
        assert!(patch(&json!({"clear_vector": 1}), None).unwrap_err().contains("true or false"));
        drop(ns);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn floats_b64(v: &[f32]) -> String {
        b64(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
    }

    #[test]
    fn named_vector_fields_keep_their_order_in_and_out() {
        // An array keeps the order given; the metric defaults to cosine.
        let given = json!({"vector": 2, "vectors": [{"name": "title", "dimensions": 3, "metric": "dot"}, {"name": "image", "dimensions": 4}]});
        let schema = schema_from(&given).unwrap();
        let fields: Vec<(&str, usize, Metric)> = schema.vectors.iter().map(|f| (f.name.as_str(), f.dims, f.metric)).collect();
        assert_eq!(fields, [("", 2, Metric::Cosine), ("title", 3, Metric::Dot), ("image", 4, Metric::Cosine)]);
        let out = schema_json(&schema);
        assert_eq!(out["vector"], json!(2));
        assert_eq!(out["vectors"], json!([{"name": "title", "dimensions": 3, "metric": "dot"}, {"name": "image", "dimensions": 4}]));
        assert_eq!(schema_from(&out).unwrap(), schema);

        // Without a default vector: "vector" stays null.
        let only = schema_from(&json!({"vectors": [{"name": "b", "dimensions": 2}, {"name": "a", "dimensions": 2, "metric": "euclidean"}]})).unwrap();
        assert_eq!(only.vector, None);
        let out = schema_json(&only);
        assert_eq!((&out["vector"], &out["vectors"]), (&Json::Null, &json!([{"name": "b", "dimensions": 2}, {"name": "a", "dimensions": 2, "metric": "euclidean"}])));
        assert_eq!(schema_from(&out).unwrap(), only);

        // A default vector declared after a named field keeps its place, as an entry named "".
        let late = Schema::new().vector_named("title", 3).vector_with(2, Metric::Dot).vector_named("image", 4);
        let out = schema_json(&late);
        assert_eq!(out["vector"], json!({"dimensions": 2, "metric": "dot"}));
        assert_eq!(out["vectors"], json!([{"name": "title", "dimensions": 3}, {"name": "", "dimensions": 2, "metric": "dot"}, {"name": "image", "dimensions": 4}]));
        let back = schema_from(&out).unwrap();
        assert_eq!(back.vectors, late.vectors);
        assert_eq!(schema_json(&back), out);
        // The "" entry alone places and declares the default vector.
        let placed = schema_from(&json!({"vectors": [{"name": "title", "dimensions": 3}, {"name": "", "dimensions": 2}]})).unwrap();
        assert_eq!((placed.vector, placed.vectors[1].name.as_str()), (Some(2), ""));
        let m = schema_from(&json!({"vector": 5, "vectors": [{"name": "title", "dimensions": 3}, {"name": "", "dimensions": 2}]})).unwrap_err();
        assert!(m.contains("given twice"), "{m}");

        // A schema without named fields has no "vectors", as before.
        assert!(schema_json(&schema_from(&json!({"vector": 3})).unwrap()).get("vectors").is_none());
        assert!(schema_json(&Schema::new()).get("vectors").is_none());
    }

    #[test]
    fn named_vector_fields_as_an_object_come_in_the_order_of_their_names() {
        let schema = schema_from(&json!({"vectors": {"title": {"dimensions": 3, "metric": "dot"}, "image": 4}})).unwrap();
        let fields: Vec<(&str, usize, Metric)> = schema.vectors.iter().map(|f| (f.name.as_str(), f.dims, f.metric)).collect();
        assert_eq!(fields, [("image", 4, Metric::Cosine), ("title", 3, Metric::Dot)]);
        assert_eq!(schema_from(&schema_json(&schema)).unwrap(), schema);
        assert!(schema_from(&json!({"vectors": {"image": 0}})).unwrap_err().contains("\"image\" must be a number of dimensions"));
        assert!(schema_from(&json!({"vectors": {"image": {"dimensions": 2, "name": "x"}}})).unwrap_err().contains("no part \"name\""));
        assert!(schema_from(&json!({"vectors": {"image": {"dimensions": 2, "metric": "manhattan"}}})).unwrap_err().contains("\"manhattan\""));
    }

    #[test]
    fn named_vector_fields_are_checked() {
        let err = |v: Json| schema_from(&json!({"vectors": v})).unwrap_err();
        assert!(err(json!(3)).contains("must be an array"));
        assert!(err(json!([3])).contains("must be an array"));
        assert!(err(json!([{"dimensions": 3}])).contains("needs a name"));
        assert!(err(json!([{"name": 1, "dimensions": 3}])).contains("name must be a string"));
        assert!(err(json!([{"name": "a"}])).contains("number of dimensions"));
        assert!(err(json!([{"name": "a", "dimensions": 3, "dims": 3}])).contains("no part \"dims\" (name, dimensions, metric)"));
        assert!(err(json!([{"name": "a", "dimensions": 3}, {"name": "a", "dimensions": 4}])).contains("\"a\" twice"));
        assert!(err(json!([{"name": "a", "dimensions": 3, "metric": "l1"}])).contains("no vector metric \"l1\""));
        assert!(schema_from(&json!({"vectors": null})).unwrap().vectors.is_empty());
        // A name the engine refuses is refused when the namespace opens.
        let dir = scratch("named-schema");
        let db = hinny::Database::open(&dir).unwrap();
        let m = db.namespace("docs", schema_from(&json!({"text": ["title"], "vectors": [{"name": "title", "dimensions": 2}]})).unwrap()).err().unwrap().to_string();
        assert!(m.contains("twice"), "{m}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn documents_patches_and_queries_take_named_vectors_in_either_form() {
        let both = json!({"key": 1, "vector": [1.0, 0.0], "vectors": {"title": [0.0, 1.0]}, "vectors_b64": {"image": floats_b64(&[0.5, 0.5, 0.0])}});
        assert!(document(&both, None).is_ok());
        assert!(document(&json!({"key": 1, "vectors": {"title": [1.0]}}), Some(vec![1.0])).is_ok(), "a default vector beside, named ones inside");
        let m = document(&json!({"key": 1, "vectors": {"title": [1.0]}, "vectors_b64": {"title": floats_b64(&[1.0])}}), None).unwrap_err();
        assert!(m.contains("\"title\" in both vectors and vectors_b64"), "{m}");
        let m = document(&json!({"key": 1, "vectors": {"": [1.0]}}), None).unwrap_err();
        assert!(m.contains("named \"\"") && m.contains("is vector,"), "{m}");
        let m = document(&json!({"key": 1, "vectors_b64": {"": "AAAAAA=="}}), None).unwrap_err();
        assert!(m.contains("is vector_b64"), "{m}");
        assert!(document(&json!({"key": 1, "vectors": [[1.0]]}), None).unwrap_err().contains("vectors must be an object"));
        assert!(document(&json!({"key": 1, "vectors": {"title": "x"}}), None).unwrap_err().contains("\"title\" must be an array of numbers"));
        assert!(document(&json!({"key": 1, "vectors_b64": {"title": "A"}}), None).unwrap_err().contains("isn't base64"));
        assert!(document(&json!({"key": 1, "vectors": null, "vectors_b64": null}), None).is_ok());
        assert!(document(&json!({"key": 1, "named": {}}), None).unwrap_err().contains("vectors_b64)"));

        assert!(patch(&json!({"vectors": {"title": [1.0]}, "vectors_b64": {"image": floats_b64(&[1.0])}, "remove": ["other"]}), None).is_ok());
        assert!(patch(&json!({"clear_vector": true, "vectors": {"title": [1.0]}}), None).is_ok(), "clearing the default vector leaves the named ones to set");
        assert!(patch(&json!({"vectors": {"": [1.0]}}), None).unwrap_err().contains("default vector is vector"));
        assert!(patch(&json!({"vectors": {"t": [1.0]}, "vectors_b64": {"t": "AAAAAA=="}}), None).unwrap_err().contains("in both"));
    }

    /// Three documents with a default vector (cosine), a "title" field (dot) and an "image" field
    /// (Euclidean), searched by each, by several, and hybrid.
    #[test]
    fn a_namespace_searches_returns_and_explains_named_vectors() {
        let dir = scratch("named");
        let db = hinny::Database::open(&dir).unwrap();
        let schema = schema_from(&json!({"text": ["body"], "vector": 2, "vectors": [{"name": "title", "dimensions": 2, "metric": "dot"}, {"name": "image", "dimensions": 3, "metric": "euclidean"}]})).unwrap();
        let ns = db.namespace("docs", schema).unwrap();
        assert_eq!(schema_json(ns.schema())["vectors"], json!([{"name": "title", "dimensions": 2, "metric": "dot"}, {"name": "image", "dimensions": 3, "metric": "euclidean"}]));
        let changes = changes(&json!([
            {"key": 1, "text": {"body": "the lease"}, "vector": [1.0, 0.0], "vectors": {"title": [2.0, 0.0]}, "vectors_b64": {"image": floats_b64(&[0.0, 0.0, 0.0])}},
            {"key": 2, "text": {"body": "the deed"}, "vector": [0.0, 1.0], "vectors": {"title": [1.0, 0.0], "image": [1.0, 0.0, 0.0]}},
            {"key": 3, "text": {"body": "a lease"}, "vectors": {"title": [0.0, 1.0]}},
        ]))
        .unwrap();
        ns.apply(changes).unwrap();

        // Stored whole: the default vector and the named ones.
        let whole = stored_document(&ns.document(1).unwrap());
        assert_eq!(whole["vector"], json!([1.0, 0.0]));
        assert_eq!(whole["vectors"], json!({"title": [2.0, 0.0], "image": [0.0, 0.0, 0.0]}));
        let three = stored_document(&ns.document(3).unwrap());
        assert!(three.get("vector").is_none(), "{three}");
        assert_eq!(three["vectors"], json!({"title": [0.0, 1.0]}));

        let run = |q: Json| -> Vec<Json> { query(&ns, &q, None).unwrap().run().unwrap().iter().map(hit).collect() };
        // One named field alone ranks by its scores (dot product).
        let hits = run(json!({"vectors": {"title": [1.0, 0.0]}}));
        let got: Vec<(u64, f64)> = hits.iter().map(|h| (h["key"].as_u64().unwrap(), h["vector_scores"]["title"].as_f64().unwrap())).collect();
        assert_eq!(got, [(1, 2.0), (2, 1.0), (3, 0.0)]);
        assert_eq!(hits[0]["vector_score"], json!(2.0));
        // Base64 the same, Euclidean: the nearest image first.
        let hits = run(json!({"vectors_b64": {"image": floats_b64(&[0.9, 0.0, 0.0])}}));
        assert_eq!(hits.iter().map(|h| h["key"].as_u64().unwrap()).collect::<Vec<_>>(), [2, 1]);
        // A query of the default vector alone answers as it always did: no vector_scores.
        let hits: Vec<Json> = query(&ns, &json!({}), Some(vec![1.0, 0.0])).unwrap().run().unwrap().iter().map(hit).collect();
        assert_eq!(hits[0]["key"], json!(1));
        assert!(hits[0].get("vector_scores").is_none(), "{}", hits[0]);

        // The default vector and a named one together, weighted: each has its score.
        let q = json!({"vectors": {"title": [0.0, 1.0]}, "vector_weights": {"": 1.0, "title": 3.0}, "limit": 3});
        let (found, fused) = query(&ns, &q, Some(vec![1.0, 0.0])).unwrap().explain().unwrap();
        let out = explained(&found, fused);
        let first = &out["hits"][0];
        assert_eq!(first["key"], json!(3), "title weighs three times the default: {out}");
        assert_eq!(first["vector_scores"], json!({"title": 1.0}));
        let by_key = |k: u64| out["hits"].as_array().unwrap().iter().find(|h| h["key"] == json!(k)).unwrap().clone();
        assert_eq!(by_key(1)["vector_scores"].as_object().unwrap().keys().collect::<Vec<_>>(), ["", "title"]);
        let fusion = &out["fusion"];
        assert_eq!(fusion["vectors"].as_object().unwrap().keys().collect::<Vec<_>>(), ["", "title"], "{fusion}");
        assert_eq!(fusion["vectors"]["title"]["found"], json!(3));
        assert_eq!(fusion["vectors"][""]["found"], json!(2));
        assert!(fusion.get("lexical").is_some() && fusion.get("both").is_some());

        // Hybrid: text with a named field.
        let (found, fused) = query(&ns, &json!({"text": "lease", "vectors": {"title": [1.0, 0.0]}}), None).unwrap().explain().unwrap();
        let out = explained(&found, fused);
        assert_eq!(out["hits"][0]["key"], json!(1), "{out}");
        assert_eq!(out["fusion"]["vectors"]["title"]["found"], json!(3));
        assert_eq!(out["fusion"]["lexical"]["found"], json!(2));

        // Weights are the engine's to check; one that isn't a number is refused here.
        assert!(query(&ns, &json!({"vectors": {"title": [1.0, 0.0]}, "vector_weights": {"title": "x"}}), None).err().unwrap().contains("must be a number"));
        assert!(query(&ns, &json!({"vector_weights": [1]}), None).err().unwrap().contains("vector_weights must be an object"));
        assert!(query(&ns, &json!({"vectors": {"title": [1.0, 0.0]}, "vector_weights": {"title": -1.0}}), None).unwrap().run().unwrap_err().to_string().contains("at least 0"));
        assert!(query(&ns, &json!({"vectors": {"": [1.0, 0.0]}}), None).err().unwrap().contains("default vector is vector"));
        assert!(query(&ns, &json!({"vectors": {"t": [1.0]}, "vectors_b64": {"t": "AAAAAA=="}}), None).err().unwrap().contains("in both"));

        // Patched: a named vector replaced, another removed, the default cleared.
        assert!(ns.patch(1, &patch(&json!({"vectors": {"title": [0.0, 5.0]}, "remove": ["image"], "clear_vector": true}), None).unwrap()).unwrap());
        let whole = stored_document(&ns.document(1).unwrap());
        assert!(whole.get("vector").is_none(), "{whole}");
        assert_eq!(whole["vectors"], json!({"title": [0.0, 5.0]}));
        let hits = run(json!({"vectors": {"title": [0.0, 1.0]}, "limit": 1}));
        assert_eq!((&hits[0]["key"], &hits[0]["vector_score"]), (&json!(1), &json!(5.0)));

        // Stats by field, in the index's order.
        let st = stats(&ns.stats());
        let names: Vec<&str> = st["vector_fields"].as_array().unwrap().iter().map(|f| f["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["", "title", "image"]);
        assert_eq!(st["vector_fields"][1], json!({"name": "title", "dimensions": 2, "metric": "dot", "generations": st["vector_fields"][1]["generations"], "clusters": st["vector_fields"][1]["clusters"]}));
        assert!(st["vector_fields"][2]["metric"] == json!("euclidean"));
        drop(ns);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn by_field_parts_only_with_named_fields() {
        let plain = hinny::Hit { key: 1, score: 1.0, text_score: None, vector_score: Some(1.0), vector_scores: vec![(String::new(), 1.0)], attributes: Vec::new(), text: Vec::new(), snippet: None };
        assert!(hit(&plain).get("vector_scores").is_none());
        let named = hinny::Hit { vector_scores: vec![("title".into(), 0.5)], ..plain.clone() };
        assert_eq!(hit(&named)["vector_scores"], json!({"title": 0.5}));
        let r = hinny::Retrieved { depth: 10, found: 1, scores: Some((0.5, 1.0)) };
        let one = FusionStats { lexical: r, vector: r, vectors: vec![(String::new(), r)], both: 0, fused: 1 };
        assert!(explained(&[], Some(one.clone()))["fusion"].get("vectors").is_none());
        let two = FusionStats { vectors: vec![(String::new(), r), ("title".into(), r)], ..one };
        assert_eq!(explained(&[], Some(two))["fusion"]["vectors"]["title"], json!({"depth": 10, "found": 1, "scores": [0.5, 1.0]}));
        assert!(stats(&Stats::default()).get("vector_fields").is_none());
        let single = Stats { vector_fields: vec![hinny::VectorFieldStats { name: String::new(), dims: 2, metric: Metric::Cosine, generations: 1, clusters: 0 }], ..Stats::default() };
        assert!(stats(&single).get("vector_fields").is_none(), "a single default vector stays compact");
    }

    #[test]
    fn interleaved_sparse_fields_keep_their_ordinals() {
        let original = Schema::new().sparse("early").text("title", 2.0).sparse("middle").text("body", 1.0).sparse("late");
        let encoded = schema_json(&original);
        assert_eq!(encoded["text"], json!([
            {"name": "early", "sparse": true},
            {"name": "title", "boost": 2.0},
            {"name": "middle", "sparse": true},
            {"name": "body", "boost": 1.0}
        ]));
        assert_eq!(encoded["sparse"], json!(["late"]));
        assert_eq!(schema_from(&encoded).unwrap(), original);
        let trailing = Schema::new().text("title", 2.0).sparse("late");
        assert_eq!(schema_json(&trailing)["text"], json!([{"name": "title", "boost": 2.0}]));
        assert_eq!(schema_json(&trailing)["sparse"], json!(["late"]));
        assert_eq!(schema_from(&schema_json(&trailing)).unwrap(), trailing);
    }

    #[test]
    fn integer_exclusive_bounds_match_fractional_values() {
        let dir = scratch("exclusive-integer-bounds");
        let db = hinny::Database::open(&dir).unwrap();
        let ns = db.namespace("docs", Schema::new().float("price")).unwrap();
        ns.apply(changes(&json!([
            {"key": 1, "floats": {"price": 1}},
            {"key": 2, "floats": {"price": 1.5}},
            {"key": 3, "floats": {"price": 2}}
        ])).unwrap()).unwrap();
        let keys = |filter| query(&ns, &json!({"filter": filter}), None).unwrap().run().unwrap().into_iter().map(|h| h.key).collect::<Vec<_>>();
        let check = || {
            assert_eq!(keys(json!({"gt": ["price", 1]})), [2, 3]);
            assert_eq!(keys(json!({"lt": ["price", 2]})), [1, 2]);
        };
        check();
        ns.flush().unwrap();
        check();
        drop(ns);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_multi_vector_query_keeps_default_only_scores_after_pagination() {
        let dir = scratch("default-only-hit");
        let db = hinny::Database::open(&dir).unwrap();
        let ns = db.namespace("docs", Schema::new().vector(2).vector_named("image", 2)).unwrap();
        ns.upsert(Document::new(1).vector(vec![1.0, 0.0]).vector_named("image", vec![1.0, 0.0])).unwrap();
        ns.upsert(Document::new(2).vector(vec![1.0, 0.0])).unwrap();
        let (q, include) = query_with_scores(&ns, &json!({"vectors": {"image": [1.0, 0.0]}, "offset": 1, "limit": 1, "fusion": "rrf"}), Some(vec![1.0, 0.0])).unwrap();
        let (found, fusion) = q.explain().unwrap();
        assert_eq!(found[0].key, 2);
        let scores = json!({"": 1.0});
        assert_eq!(hits_with_scores(&found, include)[0]["vector_scores"], scores);
        assert_eq!(explained_with_scores(&found, fusion, include)["hits"][0]["vector_scores"], scores);
        drop(ns);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
