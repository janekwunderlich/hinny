# hinny-server

An optional HTTP server exposing a Hinny database directory using the same namespaces, schemas, queries, and JSON payloads as the C interface ([`hinny.h`](../hinny-c/include/hinny.h) documents every JSON shape). Supports standalone primary mode and read-only replicas.

## Running it

```bash
cargo build --profile server -p hinny-server
target/server/hinny-server --dir data --listen 127.0.0.1:7878
```

Build with `--profile server` (defined in the workspace `Cargo.toml`): unlike `--release` (which aborts on panic), the `server` profile unwinds so an unexpected panic fails only the affected request rather than terminating the process.

### Flags

- `--dir`: database directory containing namespaces (created if missing).
- `--listen`: bind address and port (default `127.0.0.1:7878`).
- `--token` (or `HINNY_TOKEN`): requires `Authorization: Bearer <token>` on every route except `/healthz` (and CORS preflights, see `--cors-origin`). `/metrics` needs it too. Without a token, the server refuses non-loopback bind addresses.
- `--max-body-mb`: maximum HTTP request body size in MiB (default `256`).
- `--replica-interval`: how long a namespace's replica file listing is cached before flushing memory again (default `1s`; see [Replicas](#replicas)).
- `--idle-timeout`: closes a namespace no request has used for this long, such as `5m` or `1h` (default: never). See [Open namespaces](#open-namespaces).
- `--max-open-namespaces`: keeps at most this many namespaces open, closing the least recently used idle ones when another opens (default: no limit).
- `--cors-origin`: lets browser pages from this origin (`https://app.example.com`, or `*` for any) call the server. See [Browsers (CORS)](#browsers-cors).

Durations are a number followed by `ms`, `s`, `m` or `h`. A bare number means seconds.

`SIGINT` or `SIGTERM` triggers graceful shutdown: in-flight requests finish, then every open namespace checkpoints and closes cleanly.

## Routes

All request and response bodies are JSON. `{ns}` allows letters, digits, `-`, and `_`.

| Route | Request body | Response |
| :--- | :--- | :--- |
| `GET /healthz` | — | `{"ok": true}` (never needs the token) |
| `GET /metrics` | — | Prometheus text format (needs the token when one is set; see [Metrics](#metrics)) |
| `GET /v1/namespaces` | — | `{"namespaces": [names]}` |
| `PUT /v1/namespaces/{ns}` | schema | `{"name", "schema"}` (opens or creates) |
| `GET /v1/namespaces/{ns}` | — | `{"name", "schema", "stats"}` |
| `DELETE /v1/namespaces/{ns}` | — | `{"deleted": name}` (`423` if open in another process) |
| `POST /v1/namespaces/{ns}/apply` | `[documents and {"delete": key}]` | `{"changes": n}` (one atomic batch) |
| `GET /v1/namespaces/{ns}/documents/{key}` | — | `{"attributes", "text"}` (add `?full=true` for `{"key", "version", "attributes", "text", "vector"?, "vectors"?}`) |
| `DELETE /v1/namespaces/{ns}/documents/{key}` | — | `{"ok": true}` |
| `POST /v1/namespaces/{ns}/query` | query object | `{"hits": [...]}` (best first) |
| `POST /v1/namespaces/{ns}/explain` | query object | `{"hits": [...], "fusion": ...}` |
| `GET /v1/namespaces/{ns}/versions` | — | `{"versions": {"<key>": version}}` |
| `POST /v1/namespaces/{ns}/verify` | — | `{"segments", "unchecked_segments", "text_files"}` |
| `POST /v1/namespaces/{ns}/count` | `{"filter"?}` | `{"count": n}` |
| `POST /v1/namespaces/{ns}/count_by` | `{"attribute", "filter"?, "limit"?}` | `{"counts": [[value, n]]}` |
| `POST /v1/namespaces/{ns}/delete_where` | `{"filter"}` | `{"deleted": n}` |
| `POST /v1/namespaces/{ns}/patch` | `{"key", "patch", "if"?}` | `{"patched": true\|false}` |
| `POST /v1/namespaces/{ns}/patch_where` | `{"filter", "patch"}` | `{"patched": n}` |
| `POST /v1/namespaces/{ns}/upsert_if` | `{"document", "if"}` | `{"written": true\|false}` |
| `POST /v1/namespaces/{ns}/delete_if` | `{"key", "if"}` | `{"deleted": true\|false}` |
| `POST /v1/namespaces/{ns}/fork` | `{"name"}` | `{"name", "schema"}` |
| `POST /v1/namespaces/{ns}/flush`, `/optimize`, `/sync` | — | `{"ok": true}` |
| `GET /v1/namespaces/{ns}/replica` | — | `{"state", "id", "schema", "manifest", "files": [{"name", "size"}]}` |
| `GET /v1/namespaces/{ns}/replica/files/{name}` | — | raw file bytes with `Content-Length` |

### Payload notes

- **Schemas:** Namespaces open lazily on first use. Sending `PUT` to an existing namespace validates compatibility and grows the schema where allowed (adding text fields, attributes, or a vector if absent). `"vector": 384` uses cosine similarity; `"vector": {"dimensions": 384, "metric": "euclidean" | "dot" | "cosine"}` selects a metric (immutable once set; mismatch returns `400`).
- **Patches & conditional writes:** A patch accepts any document fields except `key` (`version`, `text`, `sparse`, `ints`, `floats`, `strings`, `tags`, `vector`/`vector_b64`, `clear_vector`) plus `"remove": [names]`. Setting `"clear_vector": true` removes the document's vector (cannot be combined with `"vector"` or `"vector_b64"`). Because sparse term maps are not stored raw, patching a namespace with sparse fields must either resupply `"sparse"` or include the field in `"remove"` (otherwise `400`). `"if"` takes any filter evaluated atomically with the write under the writer lock. Patching reads and rewrites the document (requiring stored text).
- **Pagination:** Set `"offset": n` on `/query` or `/explain` to skip the first `n` ranked results before applying `"limit"`.
- **64-bit integers:** Full document responses return keys and versions as JSON numbers. `/versions` uses string keys and numeric versions. Use a lossless JSON parser for numbers above JavaScript's safe integer limit (2^53 - 1).
- **Search-as-you-type:** Set `"typing": 32` on a query to treat the final word as an incomplete prefix and expand it to the 32 most frequent matching terms.
- **Compact vectors:** Pass `"vector": [0.1, 0.9, ...]` or `"vector_b64": "..."` (base64-encoded little-endian `f32` bytes) in both documents and queries—roughly a quarter the payload size with no float parsing.
- **Named vector fields:** A schema's `"vectors"` declares more embeddings per document beside the default `"vector"` (or without it), each with its own dimensions and metric: `"vectors": [{"name": "title", "dimensions": 384, "metric": "dot"}, {"name": "image", "dimensions": 512}]` (metric cosine unless named). The array's order is the fields' order in the index: `PUT` the schema again with fields appended to add some; moving or changing one is `400`. `"vectors"` may also be an object, `{"image": 512, "title": {"dimensions": 384, "metric": "dot"}}`, taken in the order of its names. A default vector declared after named fields is described as a `"vectors"` entry named `""` at its place.
  - Documents, patches, `upsert_if` and queries carry named vectors as `"vectors": {"title": [...]}` or `"vectors_b64": {"image": "..."}` (a field in one of the two). The default vector stays `"vector"`/`"vector_b64"`; `""` in `"vectors"` is `400`. A patch's `"remove"` takes named vectors away too; `"clear_vector"` is the default vector's.
  - A query of one named field ranks by its scores; several fields (the default `"vector"` among them if given) are fused, and with `"text"` the query is hybrid: `"vector_weights": {"title": 2, "": 1}` shares the vectors' part among the fields (`""` is the default vector; 1 each unless given). When a query searches a named field, every hit with a vector score carries `"vector_scores"` for the fields that found it, including `{"": 0.77}` when only the default vector found it. `/explain`'s `"fusion"` has `"vectors": {name: {"depth", "found", "scores"}}`, and `GET /v1/namespaces/{ns}` reports `"stats": {"vector_fields": [{"name", "dimensions", "metric", "generations", "clusters"}]}` for namespaces with named vectors.

### Examples

```bash
H='Authorization: Bearer secret'   # with --token secret
curl -X PUT localhost:7878/v1/namespaces/docs -H "$H" \
  -d '{"text": [{"name": "body", "language": "english"}], "ints": ["year"], "tags": ["labels"], "vector": 3}'

curl -X POST localhost:7878/v1/namespaces/docs/apply -H "$H" -d '[
  {"key": 1, "text": {"body": "The lease for the flat"}, "ints": {"year": 2025},
   "tags": {"labels": ["home", "contract"]}, "vector": [0.1, 0.9, 0.0]},
  {"delete": 7}]'

curl -X POST localhost:7878/v1/namespaces/docs/query -H "$H" \
  -d '{"text": "apartment lease", "vector": [0.1, 0.8, 0.1], "filter": {"eq": ["labels", "home"]}, "limit": 10}'

curl localhost:7878/v1/namespaces/docs/documents/1 -H "$H"

curl -X POST localhost:7878/v1/namespaces/docs/count_by -H "$H" -d '{"attribute": "labels", "limit": 10}'

curl -X POST localhost:7878/v1/namespaces/docs/delete_where -H "$H" -d '{"filter": {"range": ["year", null, 2020]}}'

curl -X POST localhost:7878/v1/namespaces/docs/fork -H "$H" -d '{"name": "docs-trial"}'

curl -X POST localhost:7878/v1/namespaces/docs/patch -H "$H" \
  -d '{"key": 1, "patch": {"tags": {"labels": ["home", "signed"]}, "remove": ["year"]}, "if": {"eq": ["labels", "home"]}}'

curl -X POST localhost:7878/v1/namespaces/docs/upsert_if -H "$H" \
  -d '{"document": {"key": 1, "ints": {"year": 2026}}, "if": {"range": ["year", null, 2025]}}'

curl -X POST localhost:7878/v1/namespaces/docs/query -H "$H" -d '{"text": "apartment le", "typing": 32}'

# Named vector fields: a title and an image embedding per document, searched together.
curl -X PUT localhost:7878/v1/namespaces/media -H "$H" \
  -d '{"text": ["caption"], "vectors": [{"name": "title", "dimensions": 3, "metric": "dot"}, {"name": "image", "dimensions": 4}]}'

curl -X POST localhost:7878/v1/namespaces/media/apply -H "$H" -d '[
  {"key": 1, "text": {"caption": "A red bicycle"}, "vectors": {"title": [0.2, 0.9, 0.1], "image": [0.5, 0.1, 0.0, 0.8]}}]'

curl -X POST localhost:7878/v1/namespaces/media/query -H "$H" \
  -d '{"text": "bicycle", "vectors": {"title": [0.1, 0.9, 0.0], "image": [0.4, 0.2, 0.0, 0.9]}, "vector_weights": {"image": 2}}'
```

## Open namespaces

A namespace opens on its first request and then stays open, so later requests share its handle. By default it stays open until shutdown. On a server with many tenants or many forks, that means file descriptors and mapped memory keep growing. Two flags limit it (the Rust API has `Server::set_idle_timeout` and `Server::set_max_open_namespaces`):

- `--idle-timeout 5m` closes a namespace that no request has used for 5 minutes. A background sweep checks every quarter of the timeout, at most every 30 s.
- `--max-open-namespaces 100` closes the least recently used idle namespace each time opening another one goes over 100.

A namespace that a request is using is never closed, so the cap is soft: if every open namespace is busy, the count can briefly exceed it. Closing a namespace checkpoints what it holds in memory, the same as a clean shutdown. The next request that names it opens it again, with all of its data. These flags apply only to a primary. A replica's copies stay open.

## Browsers (CORS)

With `--cors-origin <origin>`, every response, including errors, carries `Access-Control-Allow-Origin: <origin>`. When the origin is not `*`, responses also carry `Vary: Origin`. The server answers every `OPTIONS` request (a preflight) with `204` before checking the token, because browsers don't send credentials on preflights. That response includes `Access-Control-Allow-Methods: GET, POST, PUT, DELETE, OPTIONS`, `Access-Control-Allow-Headers: Authorization, Content-Type` and `Access-Control-Max-Age: 86400`. Without the flag, the server sends no CORS headers.

## Metrics

`GET /metrics` returns counters in the Prometheus text format (`text/plain; version=0.0.4`). When `--token` is set, the request needs the token, the same as `/v1/...`: point the scraper's `authorization` (bearer token) setting at it. `/healthz` stays open for liveness checks and reveals nothing.

| Metric | Type | What it counts |
| :--- | :--- | :--- |
| `hinny_requests_total{method, status}` | counter | Responses sent, including `401`s, `404`s and preflights |
| `hinny_request_duration_seconds_sum{method}`, `_count{method}` | summary | Time to answer requests, up to the response head (a streamed replica file's body isn't included) |
| `hinny_namespaces_open` | gauge | Namespaces held open (primary only) |
| `hinny_namespaces_evicted_total` | counter | Namespaces closed for being idle or over the cap |
| `hinny_documents` | gauge | Live passages across the open namespaces (primary only). Each document written through the namespace API has one passage. |
| `hinny_segments` | gauge | Segments across the open namespaces (primary only) |
| `hinny_memtable_bytes`, `hinny_log_bytes` | gauge | Unflushed writes and log files across the open namespaces (primary only) |

The namespace gauges cover only open namespaces: a scrape never opens a closed one. A namespace that is being opened, closed or deleted at the moment of the scrape is left out of it. On a replica, whose copies the replica itself holds, only the request counters and `hinny_namespaces_evicted_total` are reported.

## Errors

```json
{"error": {"code": "not_found", "message": "no namespace \"docs\""}}
```

| Status | Code | Cause |
| :--- | :--- | :--- |
| `400` | `invalid` | Malformed JSON or invalid schema, document, query, or option |
| `401` | `unauthorized` | Missing or invalid bearer token |
| `404` | `not_found` | Unknown namespace, document, route, or compacted replica file |
| `405` | `read_only` | Write request sent to a read replica |
| `409` | `exists` | Fork target name already exists |
| `413` | `too_large` | Request body exceeds `--max-body-mb` |
| `423` | `locked` | Namespace is locked by another writer or busy past 10 s |
| `504` | `timeout` | Query exceeded `timeout_ms` |
| `500` | `io` | Storage or engine I/O error |

## Replicas

A replica mirrors a primary server's namespaces into its own local directory and answers reads locally, keeping writes routed to the single primary.

```bash
# Primary
target/server/hinny-server --dir data --listen 10.0.0.5:7878 --token secret

# Read replica
target/server/hinny-server --dir copy --listen 127.0.0.1:7879 \
  --replica-of http://10.0.0.5:7878 --primary-token secret --sync-every 1s
```

- `--replica-of`: primary URL (`http://` or `https://`).
- `--primary-token` (or `HINNY_PRIMARY_TOKEN`): bearer token for authenticating to the primary (`--token` remains the replica's own client token).
- `--sync-every`: polling interval across namespaces (default `1s`).
- `--dir`: local mirror directory (non-replica namespaces placed here are left untouched and skipped).

**Served routes:** Read routes (`GET /v1/namespaces`, `GET /v1/namespaces/{ns}`, document fetches, `query`, `explain`, `versions`, `verify`, `count`, `count_by`). All mutating routes—including `flush`, `optimize`, `sync`, and replica endpoints—return `405 read_only`.

**How syncing works:** On startup and every `--sync-every`, the replica fetches each namespace's file listing from the primary. It stages changed generations using hard links for reusable files and downloads the missing files. It opens and verifies the staged generation before publishing it and pruning obsolete files. New namespaces appear on the next cycle. In-flight queries can finish on the generation they already opened.

**Freshness & primary overhead:** Acknowledged writes reach replicas in roughly `--replica-interval` + `--sync-every` + transfer time (~2 s with defaults). Each namespace is internally consistent to one primary snapshot, though separate namespaces may sync a moment apart. If the primary is unreachable, the replica continues serving its latest local snapshot. On the primary, generating a listing flushes unflushed memtable data into a segment; caching listings for `--replica-interval` caps this to at most one small segment per namespace per interval.

**Interruption safety:** Files download to `<name>.part` and rename only when complete. Ordinary updates replace the live manifest atomically. When the namespace directory itself needs to change, the previous directory stays available for restart recovery until publication completes. The next sync can reuse finished downloads for the same listing and retries a failed cached-reader refresh. If the primary merges away a listed file before download, the replica retries from a fresh listing.

**Upgrading from 0.3 to 0.4:** Upgrade replicas first and confirm they can sync from the 0.3 primary. Then upgrade the primary and enable named vector fields. Even one named vector field writes Schema v6 and requires a 0.4 reader. Data for named vector fields can also use Manifest Format 9 and Segment v10.

To embed local replica syncing directly inside a Rust application without running a second HTTP server, use [`hinny-replica`](../hinny-replica/README.md).

## Current limitations

- **Single writer:** One primary process owns writes per database directory; horizontal sharding and object storage are not implemented.
- **Polling replication:** Replicas poll on `--sync-every` rather than receiving push notifications.
- **Open namespaces:** Without `--idle-timeout` or `--max-open-namespaces`, namespaces stay open until shutdown. On a replica they always do.
- **No built-in TLS:** Speaks plain HTTP; terminate TLS at a reverse proxy (Caddy, nginx) outside loopback.
- **Single bearer token:** One shared token grants access to all namespaces.
