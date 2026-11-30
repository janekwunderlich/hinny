import * as stylex from '@stylexjs/stylex'
import type { ReactNode } from 'react'
import { CodeTabs, InlineCode } from '#/components/CodeBlock'
import { InstallNotes } from '#/components/Install'
import { ExternalLink, Link } from '#/components/Link'
import { Note, P } from '#/components/Prose'
import { SearchDemo } from '#/components/SearchDemo'
import { focus, link, text } from '#/components/styles'
import { firstQuery } from '#/data/samples'
import { GITHUB_URL } from '#/data/site'
import { colors, fonts, media, radii, sizes, space, type } from '../tokens.stylex'

const parts = [
  { label: 'Full text', text: 'Block-max MaxScore BM25 over bit-packed postings. Snowball stemming in 18 languages.' },
  { label: 'Vectors', text: '1-bit RaBitQ codes over shared clusters, reranked from f16 rows only when the error bound requires it. Cosine, Euclidean, and dot product.' },
  { label: 'Learned sparse', text: 'SPLADE-style term weights scored by dot product on the same posting lists as BM25.' },
  { label: 'Filters', text: 'Ranges, sets, prefixes, globs, tags, and boolean logic evaluated inside each retriever before a doc enters top k.' },
  { label: 'Writes', text: 'Atomic batches via a CRC32 write-ahead log. Searchable on return, crash-safe on SIGKILL, explicit sync() and flush() for disk durability. Readers never lock writers.' },
  { label: 'Storage', text: 'Immutable memory-mapped segments merged in the background. Versioned formats tested with 344 fault-injection cases and 40 SIGKILLs.' },
]

const writes: [string, string][] = [
  ['Batch', 'Atomic upserts & deletes, one seq'],
  ['Log', 'CRC32 record, all or nothing'],
  ['Memtable', 'Live immediately, vectors in f16'],
  ['Segment', 'Postings, codes, columns flushed in background'],
]

const reads: [string, string][] = [
  ['Snapshot', 'Lock-free view of segments + memtable'],
  ['Retrievers', 'Block-max BM25, 1-bit RaBitQ + f16 rerank'],
  ['Fusion', '0–1 min-max blend (default 50/50) or RRF'],
  ['Hits', 'Ranked docs with text and snippets'],
]

const rag = String.raw`chunks = db.namespace("chunks", text="text", ints=["page"], strings=["source"], vector=768)
chunks.upsert_many(
    {"key": hinny.key(f"{path}#{i}"), "text": chunk, "attrs": {"source": path, "page": page}, "vector": vec}
    for i, (chunk, page, vec) in enumerate(split_and_embed(path))
)

hits = chunks.query(text=question, vector=embed(question), filter=attr("source").prefix("handbook/"), limit=8)
context = "\n\n".join(h.text["text"] for h in hits)`

const memory = String.raw`memory = db.namespace("memory", text="note", strings=["user", "kind"], ints=["at"], vector=768)

def remember(user, note, kind="fact"):
    key = hinny.key(f"{user}:{note}")
    memory.upsert(key, text=note, attrs={"user": user, "kind": kind, "at": int(time.time())}, vector=embed(note))

def recall(user, question, since=0):
    scope = (attr("user") == user) & (attr("at") >= since)
    return memory.query(text=question, vector=embed(question), filter=scope, limit=8)`

const sparse = String.raw`ns = db.namespace("docs", text="body", sparse=["terms"], vector=256, language="english")
ns.upsert(1, text="...", sparse={"terms": {"lease": 1.4, "rent": 0.6}}, vector=v)   # weights from a sparse model

hits = ns.query(sparse={"terms": query_weights}, vector=query_vector)    # sparse + vectors`

const batches = String.raw`before = docs.snapshot()
docs.apply(upsert=[{"key": 7, "text": "New task"}], delete=[2])
print(before.text(2)["body"])  # Bring the bicycle indoors
print(docs.text(2))            # None`

const styles = stylex.create({
  parts: { display: 'grid' },
  part: {
    display: 'grid',
    gridTemplateColumns: { default: '9rem minmax(0, 1fr)', [media.phone]: 'minmax(0, 1fr)' },
    columnGap: space.x5,
    rowGap: space.x1,
    paddingBlock: space.x4,
    borderTopWidth: sizes.hair,
    borderTopStyle: 'solid',
    borderTopColor: colors.line,
  },
  partFirst: { borderTopWidth: 0, paddingTop: 0 },

  api: { display: 'grid' },
  sig: { paddingTop: space.x5, fontFamily: fonts.mono, fontSize: type.code, lineHeight: 1.7, fontWeight: 500, color: colors.fg, overflowWrap: 'anywhere', fontVariantLigatures: 'none' },
  entry: { scrollMarginTop: '88px' },
  does: { paddingTop: space.x2, paddingBottom: space.x5, borderBottomWidth: sizes.hair, borderBottomStyle: 'solid', borderBottomColor: colors.line },

  flow: { display: 'grid', gap: space.x6 },
  lane: { display: 'grid', gap: space.x3 },
  steps: { display: 'grid', gridTemplateColumns: { default: 'repeat(4, minmax(0, 1fr))', [media.phone]: 'minmax(0, 1fr)' }, gap: space.x2 },
  step: { display: 'grid', gap: space.x1, alignContent: 'start', padding: space.x4, borderRadius: radii.card, backgroundColor: colors.surface },
  stepNumber: { fontFamily: fonts.mono, fontSize: type.micro, lineHeight: '16px', color: colors.muted },
})

function Steps({ steps }: { steps: [string, string][] }) {
  return (
    <ol {...stylex.props(styles.steps)}>
      {steps.map(([name, what], i) => (
        <li key={name} {...stylex.props(styles.step)}>
          <span {...stylex.props(styles.stepNumber)}>{i + 1}</span>
          <span {...stylex.props(text.title)}>{name}</span>
          <span {...stylex.props(text.meta)}>{what}</span>
        </li>
      ))}
    </ol>
  )
}

type Section = { id: string; title: string; body: ReactNode }
export type Doc = {
  slug: string
  group: 'Get started' | 'Guides' | 'Reference'
  title: string
  description: string
  sections: Section[]
}

function python(code: string) {
  return <CodeTabs tabs={[{ name: 'Python', code }]} />
}

const quickstartCode = `import hinny

db = hinny.Database("hinny-quickstart")
docs = db.namespace("notes", text="body", strings=["kind"])
docs.upsert(1, text="Renew the apartment lease", attrs={"kind": "task"})
docs.upsert(2, text="Bring the bicycle indoors", attrs={"kind": "reminder"})

for hit in docs.query(text="lease"):
    print(hit.key, hit.text["body"])`

export const quickstart: Doc = {
  slug: '', group: 'Get started', title: 'Quickstart',
  description: 'Create a local database, index two notes, and find one by its text.',
  sections: [
    { id: 'install', title: 'Install Hinny', body: <InstallNotes /> },
    { id: 'first', title: 'Index and search two notes', body: <>
      <P>Save this as <InlineCode>search.py</InlineCode>. Hinny creates the database directory on the first run. Running it again replaces the same two keys.</P>
      {python(quickstartCode)}
    </> },
    { id: 'result', title: 'Run the query', body: <>
      <P>In your uv project, run <InlineCode>uv run python search.py</InlineCode>. In an activated pip environment, run <InlineCode>python search.py</InlineCode>.</P>
      <CodeTabs tabs={[{ name: 'Output', lang: 'shell', code: '1 Renew the apartment lease' }]} />
      <P>Try searching for <InlineCode>bicycle</InlineCode> to retrieve the second note.</P>
    </> },
  ],
}

export const apiEntries = [
  { id: 'namespace', names: 'namespace open delete Database',
    signature: <>Database(path), db.namespace(name, text=…, ints=…, floats=…, strings=…, tags=…, vector=dims, metric="cosine"), db.open(name)</>,
    detail: <>Opens or creates a namespace. Attributes support integers, floats, strings, and tags (multi-string lists). Schemas can grow over time. <InlineCode>metric</InlineCode> selects <InlineCode>"cosine"</InlineCode> (default), <InlineCode>"euclidean"</InlineCode>, or <InlineCode>"dot"</InlineCode> and is fixed once set. <InlineCode>language="english"</InlineCode> (or any of 18 Snowball languages) enables stemming and drops stopwords by default for English and German (<InlineCode>stopwords=False</InlineCode> keeps them); analyzers are fixed once the namespace holds data. <InlineCode>db.open(name)</InlineCode> opens an existing namespace with its stored schema; <InlineCode>db.delete(name)</InlineCode> removes a closed namespace and all its files.</>,
  },
  { id: 'upsert', names: 'upsert upsert_many',
    signature: <>ns.upsert(key, text=…, attrs=…, vector=…), ns.upsert_many(docs)</>,
    detail: <>Writes are immediately searchable and survive a process crash on return. The WAL is OS-buffered; call <InlineCode>ns.sync()</InlineCode> for an explicit storage durability boundary. NumPy <InlineCode>float32</InlineCode> arrays are read in place. <InlineCode>upsert_many</InlineCode> commits an iterable as one atomic batch.</>,
  },
  { id: 'query', names: 'query',
    signature: <>ns.query(text=…, vector=…, sparse=…, filter=…, limit=10, order_by=…)</>,
    detail: <>Runs text, vector, sparse, or any combination together. With only a filter, lists matching documents in <InlineCode>order_by</InlineCode> order. Hits include stored text and a highlighted snippet by default.</>,
  },
  { id: 'typing', names: 'typing',
    signature: <>ns.query(text="tax ret", typing=32)</>,
    detail: <>Search-as-you-type: treats the final word as an incomplete prefix and expands it to the top 32 matching terms, so "tax ret" matches "tax return".</>,
  },
  { id: 'fusion', names: 'fusion text_weight',
    signature: <>text_weight=0.5, fusion="rrf"</>,
    detail: <>By default, each retriever's scores are min-max scaled to 0–1 and blended 50/50. Lower <InlineCode>text_weight</InlineCode> when your embedding model is strong on the domain; raise it when exact names and codes matter more. Pass <InlineCode>fusion="rrf"</InlineCode> for Reciprocal Rank Fusion.</>,
  },
  { id: 'explain', names: 'explain text_candidates vector_candidates sparse_candidates',
    signature: <>text_candidates=200, vector_candidates=100, sparse_candidates=200, ns.explain(…)</>,
    detail: <>Controls how many candidates each retriever gathers before fusion (fixed regardless of <InlineCode>limit</InlineCode>, raised automatically if <InlineCode>limit</InlineCode> is larger). <InlineCode>explain()</InlineCode> returns the hits alongside fusion diagnostics: each retriever's depth, match count, score range, and overlap.</>,
  },
  { id: 'attr', names: 'attr between one_of prefix contains glob iglob has has_any has_all',
    signature: <>attr("kind") == "pdf", &gt;=, .between(), .one_of(), .prefix(), .contains(), .glob(), .iglob(), .has(), .has_any(), .has_all(), &amp; | ~</>,
    detail: <>Filters evaluated inside the search so filtered results stay exact. Numeric filters accept ints or floats. <InlineCode>.glob()</InlineCode> and <InlineCode>.iglob()</InlineCode> match full strings with <InlineCode>*</InlineCode> and <InlineCode>?</InlineCode>. On tags, use <InlineCode>.has("tax")</InlineCode>, <InlineCode>.has_any([…])</InlineCode>, and <InlineCode>.has_all([…])</InlineCode>; string predicates match when any tag on the document matches.</>,
  },
  { id: 'count', names: 'count count_by',
    signature: <>ns.count(filter), ns.count_by("kind", filter, limit)</>,
    detail: <>Counts documents matching a filter directly from attribute columns, or groups counts by attribute value. Documents with tags are counted once per tag.</>,
  },
  { id: 'apply', names: 'apply delete_many snapshot',
    signature: <>ns.apply(upsert=…, delete=…), ns.delete_many(keys), ns.snapshot()</>,
    detail: <>Atomic mixed write/delete batches, and point-in-time snapshots that remain isolated from later writes and merges.</>,
  },
  { id: 'delete_where', names: 'delete_where',
    signature: <>ns.delete_where(filter)</>,
    detail: <>Deletes every document matching a filter in one atomic batch and returns the count deleted.</>,
  },
  { id: 'patch', names: 'patch patch_where',
    signature: <>ns.patch(key, attrs=…, remove=…), ns.patch_where(filter, attrs=…)</>,
    detail: <>Updates specific fields of a document while keeping the rest, removing any names listed in <InlineCode>remove</InlineCode>. <InlineCode>patch_where</InlineCode> applies a patch across all documents matching a filter and returns the count updated. Because segments are immutable, patching reads and rewrites the document (requiring stored text).</>,
  },
  { id: 'upsert_if', names: 'upsert_if delete_if',
    signature: <>ns.upsert_if(key, condition, …), ns.delete_if(key, condition), ns.patch(key, …, condition=…)</>,
    detail: <>Conditional writes checked atomically under the writer lock for optimistic concurrency (for example, writing only when a revision attribute is below the new one). <InlineCode>upsert_if</InlineCode> also inserts when the key is missing; <InlineCode>patch</InlineCode> and <InlineCode>delete_if</InlineCode> do not. Each returns whether it wrote.</>,
  },
  { id: 'fork', names: 'fork',
    signature: <>ns.fork("sandbox")</>,
    detail: <>Creates an independent namespace initialized from the current state for sandboxes, experiments, or migrations. Files are hard-linked rather than copied, so forking takes milliseconds and uses zero extra disk until writes diverge (3.9 ms on 1M docs; 8.9 ms with 10,000 unflushed docs in memory).</>,
  },
  { id: 'set_limits', names: 'set_limits timeout',
    signature: <>timeout=, ns.set_limits(max_batch_bytes=…, flush_bytes=…)</>,
    detail: <>Queries past <InlineCode>timeout</InlineCode> raise <InlineCode>TimeoutError</InlineCode> instead of returning partial hits. Batches over <InlineCode>max_batch_bytes</InlineCode> (1 GiB default) raise <InlineCode>ValueError</InlineCode> before writing. Memtables flush at <InlineCode>flush_bytes</InlineCode> (256 MiB) or 20,000 passages. <InlineCode>ns.stats()</InlineCode> exposes memory use, active background work, and pinned segments.</>,
  },
  { id: 'sync', names: 'sync',
    signature: <>ns.sync()</>,
    detail: <>Flushes prior WAL writes to storage without building segments. Writes after the last successful sync can be lost on OS crash or power loss. Check I/O errors explicitly; cleanup on drop is best-effort. Durability depends on the filesystem and device honoring sync calls (non-Unix directory entries are not synced).</>,
  },
  { id: 'optimize', names: 'optimize flush stats verify key',
    signature: <>ns.optimize(), ns.flush(), ns.stats(), ns.verify(), hinny.key("any string")</>,
    detail: <>Compact into one segment after a bulk load, sync and flush memory to disk, inspect stats, verify every file against its checksums, and hash string IDs into stable 64-bit integer keys.</>,
  },
]

function MethodLink({ method }: { method: string }) {
  return <Link to="/docs/$slug" params={{ slug: method }} {...stylex.props(link.inline, focus.ring)}>{method}()</Link>
}

export const articles: Doc[] = [
  {
    slug: "filtering", group: "Guides", title: "Filter results",
    description: "Narrow a search to a subset of documents using their stored attributes.",
    sections: [
      { id: "filter", title: "Apply a filter", body: <>
        <P>Continue with the notes namespace from the quickstart. The kind attribute was declared as a string when the namespace was created.</P>
        {python(`from hinny import attr

tasks = attr("kind") == "task"
hits = docs.query(text="lease", filter=tasks)
print([hit.key for hit in hits])  # [1]`)}
      </> },
      { id: "combine", title: "Combine conditions", body: <>
        <P>Use parentheses around comparisons. Combine filters with <InlineCode>&amp;</InlineCode> for intersection, <InlineCode>|</InlineCode> for union, or <InlineCode>~</InlineCode> to exclude matches.</P>
        {python(`selected = tasks | (attr("kind") == "reminder")
print(docs.count(selected))  # 2`)}
      </> },
    ],
  },
  {
    slug: "hybrid-search", group: "Guides", title: "Combine text and vectors",
    description: "Find exact terms and paraphrases in the same query.",
    sections: [
      { id: "why", title: "Explore the rankings", body: <>
        <P>BM25 matches exact names, IDs, and error codes. Vectors catch paraphrases when the wording differs. Adjust the blend to see which documents move up when the words or the meaning carry more weight.</P>
        <SearchDemo />
      </> },
      { id: "hybrid", title: "Run a hybrid query", body: <>
        <P>Generate the document embedding and query embedding with the same 384-dimensional model. In the examples, <InlineCode>emb</InlineCode> represents the document and <InlineCode>q</InlineCode> represents the query.</P>
        <CodeTabs tabs={firstQuery} />
      </> },
      { id: "sparse", title: "Add learned sparse terms", body: <>
        <P>Store term weights from SPLADE or OpenSearch inference-free encoders, scored by dot product with the same block-max pruning as BM25. Weights are stored to hundredths.</P>
        <CodeTabs tabs={[{ name: 'Python', code: sparse }]} />
      </> },
    ],
  },
  {
    slug: "updating-documents", group: "Guides", title: "Update documents",
    description: "Replace a note, change individual fields, or read a consistent view across a batch of writes.",
    sections: [
      { id: "patch", title: "Change a field", body: <>
        <P>Continue with the quickstart database. Use <MethodLink method="upsert" /> to replace the whole document at a key. To change just its kind while keeping its text, patch the attribute.</P>
        {python(`changed = docs.patch(1, attrs={"kind": "done"})
print(changed, docs.text(1)["body"])  # True Renew the apartment lease`)}
      </> },
      { id: "batches", title: "Write an atomic batch", body: <>
        <P>Every write is an atomic batch with a monotonic sequence number. Queries read an immutable view and never block writers. <InlineCode>snapshot()</InlineCode> pins a view for as long as you hold it. One process writes at a time; others can open read-only snapshots.</P>
        <P>Read the same key before and after the batch with <MethodLink method="snapshot" />.</P>
        <CodeTabs tabs={[{ name: 'Python', code: batches }]} />
      </> },
    ],
  },
  {
    slug: "retrieval", group: "Guides", title: "Build a retrieval pipeline",
    description: "Store chunks and memories with the metadata you need to retrieve them later.",
    sections: [
      { id: "rag", title: "Retrieve context for RAG", body: <>
        <P>Store chunks as documents with source metadata as attributes. Query with the question as both text and vector.</P>
        <CodeTabs tabs={[{ name: 'Python', code: rag }]} />
      </> },
      { id: "memory", title: "Recall agent memories", body: <>
        <P>
          Writes are live on return, so an agent can recall on its next turn what it just stored. Keep each memory as a document, scope it with attributes (user, kind, timestamp), and query with both text and vector under a filter. Reusing a key overwrites in place; <InlineCode>delete_where</InlineCode> drops matching memories in one atomic batch.
        </P>
        <CodeTabs tabs={[{ name: 'Python', code: memory }]} />
      </> },
    ],
  },
  {
    slug: "architecture", group: "Reference", title: "How Hinny works",
    description: "Follow a write and a query through a namespace.",
    sections: [
      { id: "parts", title: "Inside a namespace", body: <>
        <dl {...stylex.props(styles.parts)}>
          {parts.map((p, i) => (
            <div key={p.label} {...stylex.props(styles.part, i === 0 && styles.partFirst)}>
              <dt {...stylex.props(text.title)}>{p.label}</dt>
              <dd {...stylex.props(text.body)}>{p.text}</dd>
            </div>
          ))}
        </dl>
      </> },
      { id: "how", title: "Write and query paths", body: <>
        <P>
          A checksummed WAL for fresh writes, immutable memory-mapped segments for everything else, background merges, and 1-bit RaBitQ vectors reranked at half precision only when needed. Full architecture details live in{' '}
          {GITHUB_URL ? (
            <ExternalLink href={`${GITHUB_URL}/blob/main/DESIGN.md`} {...stylex.props(link.inline, focus.ring)}>
              <InlineCode>DESIGN.md</InlineCode>
            </ExternalLink>
          ) : (
            <InlineCode>DESIGN.md</InlineCode>
          )}
          .
        </P>
        <div {...stylex.props(styles.flow)}>
          <div {...stylex.props(styles.lane)}>
            <h3 {...stylex.props(text.eyebrow)}>A write</h3>
            <Steps steps={writes} />
          </div>
          <div {...stylex.props(styles.lane)}>
            <h3 {...stylex.props(text.eyebrow)}>A query</h3>
            <Steps steps={reads} />
          </div>
        </div>
      </> },
      { id: "bindings", title: "Source and bindings", body: <>
        <ul {...stylex.props(styles.parts)}>
          {[
            ['Rust', 'crates/hinny'], ['Python', 'bindings/python'], ['Node.js', 'bindings/node'],
            ['C', 'crates/hinny-c'], ['HTTP server', 'crates/hinny-server'],
          ].map(([name, path]) => <li key={path} {...stylex.props(styles.part)}>
            <span {...stylex.props(text.title)}>{name}</span>
            {GITHUB_URL ? <ExternalLink href={`${GITHUB_URL}/tree/main/${path}`} {...stylex.props(link.inline, focus.ring)}>{path}</ExternalLink> : <InlineCode>{path}</InlineCode>}
          </li>)}
        </ul>
      </> },
    ],
  },
  {
    slug: "python-api", group: "Reference", title: "Python API",
    description: "Look up namespaces, queries, writes, and storage operations.",
    sections: [
      { id: "api", title: "Namespace operations", body: <>
        <P>See the parameters, return value, and examples for <MethodLink method="query" />, <MethodLink method="upsert" />, and <MethodLink method="snapshot" />.</P>
        <dl {...stylex.props(styles.api)}>
          {apiEntries.map(entry => <div key={entry.id} id={entry.id} {...stylex.props(styles.entry)}>
            <dt {...stylex.props(styles.sig)}>{entry.signature}</dt>
            <dd {...stylex.props(text.body, styles.does)}>{entry.detail}</dd>
          </div>)}
        </dl>
      </> },
      { id: "http", title: "HTTP service", body: <>
        <Note>
          Need a shared service? <InlineCode>hinny-server</InlineCode> exposes the same namespaces, queries, and filters over HTTP as JSON, with optional read replicas. See{' '}
          {GITHUB_URL ? (
            <ExternalLink href={`${GITHUB_URL}/blob/main/crates/hinny-server/README.md`} {...stylex.props(link.inline, focus.ring)}>
              <InlineCode>crates/hinny-server/README.md</InlineCode>
            </ExternalLink>
          ) : (
            <InlineCode>crates/hinny-server/README.md</InlineCode>
          )}
          .
        </Note>
      </> },
    ],
  },
  {
    slug: "query", group: "Reference", title: "query()",
    description: "Search a namespace and return ranked hits.",
    sections: [
      { id: "parameters", title: "Parameters", body: <>
        <P>Pass <InlineCode>text</InlineCode> for a keyword search, <InlineCode>vector</InlineCode> for a dense query vector, or <InlineCode>sparse</InlineCode> for named term weights. Combine them for hybrid search. Use <InlineCode>filter</InlineCode> to restrict matches, <InlineCode>limit</InlineCode> for the maximum hit count (default 10), and <InlineCode>offset</InlineCode> to skip hits.</P>
      </> },
      { id: "returns", title: "Return value", body: <>
        <P>A list of <InlineCode>Hit</InlineCode> objects. Each hit has a key, score, attributes, and stored text by field. A search with no matches returns an empty list.</P>
      </> },
      { id: "example", title: "Example", body: <>
        {python('hits = docs.query(text="lease", limit=1)\nprint([hit.text["body"] for hit in hits])')}
      </> },
    ],
  },
  {
    slug: "upsert", group: "Reference", title: "upsert()",
    description: "Insert a document or replace the document at the same key.",
    sections: [
      { id: "parameters", title: "Parameters", body: <>
        <P>Supply an integer <InlineCode>key</InlineCode>. Pass <InlineCode>text</InlineCode> as a string for a single text field or as a mapping of field names to strings. Optional <InlineCode>attrs</InlineCode>, <InlineCode>vector</InlineCode>, <InlineCode>vectors</InlineCode>, and <InlineCode>sparse</InlineCode> values must match the namespace schema.</P>
      </> },
      { id: "returns", title: "Return value", body: <>
        <P>Returns <InlineCode>None</InlineCode>. Subsequent queries see the write immediately.</P>
      </> },
      { id: "example", title: "Example", body: <>
        {python('docs.upsert(1, text="Sign the new lease", attrs={"kind": "task"})\nprint(docs.text(1)["body"])  # Sign the new lease')}
      </> },
    ],
  },
  {
    slug: "snapshot", group: "Reference", title: "snapshot()",
    description: "Hold a point-in-time view of a namespace while writes continue.",
    sections: [
      { id: "parameters", title: "Parameters", body: <>
        <P>Call <InlineCode>snapshot()</InlineCode> on an open namespace. It takes no arguments.</P>
      </> },
      { id: "returns", title: "Return value", body: <>
        <P>A <InlineCode>Snapshot</InlineCode> whose reads see the state when it was created. Use it for related queries or counts that need to agree. Release the reference when you finish so old segments can be reclaimed.</P>
      </> },
      { id: "example", title: "Example", body: <>
        {python('before = docs.snapshot()\ndocs.upsert(1, text="Lease renewed")\nprint(before.text(1)["body"])  # Renew the apartment lease\nprint(docs.text(1)["body"])    # Lease renewed')}
      </> },
    ],
  },
]
