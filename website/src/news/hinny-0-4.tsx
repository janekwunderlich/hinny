import * as stylex from '@stylexjs/stylex'
import { CodeTabs, InlineCode } from '#/components/CodeBlock'
import { Figure } from '#/components/Figure'
import { Link } from '#/components/Link'
import { H2, Item, List, P, Strong } from '#/components/Prose'
import { DataTable } from '#/components/Table'
import { focus, link } from '#/components/styles'
import type { Post } from './index'
import { Blocks, Cover, InDevelopment } from './parts'

const NAMED_VECTORS = [
  {
    name: 'Python',
    lang: 'python' as const,
    code: `docs = db.namespace(
    "docs",
    text={"title": 2.0, "body": 1.0},
    vector=384,
    vectors={
        "title_emb": {"dimensions": 384, "metric": "dot"},
        "image": 512,
    },
)

docs.upsert(
    1,
    text={"title": "Lease", "body": "The apartment on Elm Street"},
    vector=body_vec,
    vectors={"title_emb": title_vec, "image": img_vec},
)

hits = docs.query(
    text="apartment lease",
    vector=q_body,
    vectors={"image": q_img},
    vector_weights={"": 0.6, "image": 0.4},
    limit=10,
    offset=0,
)`,
  },
  {
    name: 'Rust',
    lang: 'rust' as const,
    code: `let docs = db.namespace(
    "docs",
    Schema::new()
        .text("title", 2.0)
        .text("body", 1.0)
        .vector(384)
        .vector_named_with("title_emb", 384, Metric::Dot)
        .vector_named("image", 512),
)?;

docs.upsert(
    Document::new(1)
        .text("title", "Lease")
        .text("body", "The apartment on Elm Street")
        .vector(body_vec)
        .vector_named("title_emb", title_vec)
        .vector_named("image", img_vec),
)?;

let hits = docs.query()
    .text("apartment lease")
    .vector(q_body)
    .vector_named("image", q_img)
    .vector_weight("", 0.6)
    .vector_weight("image", 0.4)
    .limit(10)
    .run()?;`,
  },
  {
    name: 'Node.js',
    lang: 'js' as const,
    code: `const docs = db.namespace('docs', {
  text: { title: 2, body: 1 },
  vector: 384,
  vectors: {
    title_emb: { dimensions: 384, metric: 'dot' },
    image: 512,
  },
})

docs.upsert({
  key: 1,
  text: { title: 'Lease', body: 'The apartment on Elm Street' },
  vector: bodyVec,
  vectors: { title_emb: titleVec, image: imgVec },
})

const hits = docs.query({
  text: 'apartment lease',
  vector: qBody,
  vectors: { image: qImg },
  vectorWeights: { '': 0.6, image: 0.4 },
  limit: 10,
  offset: 0,
})`,
  },
]

const INSTALL_SNIPPETS = [
  { name: 'Python', lang: 'shell' as const, code: 'pip install hinny' },
  { name: 'Rust', lang: 'shell' as const, code: 'cargo add hinny' },
  { name: 'Node.js', lang: 'shell' as const, code: 'npm install hinny' },
  { name: 'Server', lang: 'shell' as const, code: 'cargo install hinny-server' },
]

function Body() {
  return (
    <>
      <InDevelopment />
      <P>
        Hinny 0.4 is out. It adds named multi-vector fields per document, offset pagination, full-document reads, operational controls for <InlineCode>hinny-server</InlineCode>, and the first published packages on crates.io, PyPI, and npm.
      </P>

      <H2 id="named-vectors">Several named vectors per document</H2>
      <P>
        A document can now hold up to 255 vector fields, each with its own dimensions, distance metric (<InlineCode>cosine</InlineCode>, <InlineCode>dot</InlineCode>, or <InlineCode>euclidean</InlineCode>), and independent centroid generations. Existing single-vector schemas keep the unnamed default field as <InlineCode>""</InlineCode>, so nothing breaks when adding named fields alongside it.
      </P>
      <Figure wide caption="Declaring, writing, and querying multiple named vector fields with mixed metrics and per-field fusion weights.">
        <CodeTabs tabs={NAMED_VECTORS} />
      </Figure>
      <P>
        Queries run the lexical retriever and every queried vector field in parallel on the query pool and combine them through N-way convex or RRF fusion (<InlineCode>fuse_many</InlineCode>). By default the lexical side keeps <InlineCode>text_weight</InlineCode> and the remainder splits equally across queried vector fields, overridable with <InlineCode>vector_weight</InlineCode>. Each hit reports per-field scores in <InlineCode>vector_scores</InlineCode>, and <InlineCode>explain()</InlineCode> reports per-field depths, counts, and score ranges.
      </P>
      <P>
        On disk, multi-vector namespaces introduce <Strong>Segment v10</Strong> (with an <InlineCode>EXTS</InlineCode> extension directory at header byte 192 and a required <InlineCode>VECS</InlineCode> table), <Strong>Manifest Format 9</Strong>, <Strong>Schema v6</Strong>, and <Strong>WAL tag 2</Strong>. All extensions and vector sections live inside the checksummed body so <InlineCode>verify()</InlineCode> covers them automatically.
      </P>
      <Figure boxed caption="Segment v10 layout. Field 0 stays in the existing vector slot; fields 1..N live in the EXTS/VECS directory inside the checksummed body. Single-vector namespaces without named fields continue writing v8/v9 unchanged.">
        <Blocks
          label="Segment v10 file layout: Header with extension offset, Header CRC32, Postings and attributes, Field 0 vectors, EXTS and VECS sections, then per-MiB CRC32 checksums"
          blocks={[
            { name: 'Header', note: 'v10 + EXTS offset' },
            { name: 'CRC32', note: 'header', kind: 'marked' },
            { name: 'Postings & attrs', note: 'unchanged' },
            { name: 'Field 0 vectors', note: 'slot 168' },
            { name: 'EXTS + VECS', note: 'fields 1..N' },
            { name: 'CRC32 × n', note: 'covers whole body', kind: 'marked' },
          ]}
        />
      </Figure>

      <H2 id="queries-documents-patches">Pagination, full documents, and patches</H2>
      <List>
        <Item>
          <Strong>Offset pagination:</Strong> <InlineCode>Query::offset(n)</InlineCode> across Rust, JSON, C, HTTP (<InlineCode>/query</InlineCode> and <InlineCode>/explain</InlineCode>), Python, and Node.js. Skipped hits are dropped before blob hydration when no <InlineCode>order_by</InlineCode> is set, and tie-breaking uses the public document key so pages stay deterministic.
        </Item>
        <Item>
          <Strong>Full document fetch:</Strong> <InlineCode>StoredDocument</InlineCode> and <InlineCode>document(key)</InlineCode> on <InlineCode>Namespace</InlineCode> and <InlineCode>Snapshot</InlineCode> (plus <InlineCode>hinny_document</InlineCode> in C and <InlineCode>GET /v1/namespaces/{'{ns}'}/documents/{'{key}'}?full=true</InlineCode> in HTTP) return attributes, stored text, version, and default + named vectors from one snapshot.
        </Item>
        <Item>
          <Strong>Removing vectors in patches:</Strong> <InlineCode>Patch::clear_vector()</InlineCode> drops the default vector and <InlineCode>Patch::remove(name)</InlineCode> now drops named vector fields too. Partial patches validate all fields upfront and refuse to silently erase unstored text postings if a namespace evolved from <InlineCode>store_text(false)</InlineCode> to <InlineCode>true</InlineCode>.
        </Item>
        <Item>
          <Strong>Binding parity:</Strong> <InlineCode>hinny::key(&amp;str)</InlineCode> is exported in Rust and shared across C, Python, and Node.js. Python and Node.js gain read-only handles (<InlineCode>open_read_only</InlineCode>, <InlineCode>refresh</InlineCode>), cross-database forks (<InlineCode>fork_into</InlineCode>), and per-field text analyzers. <InlineCode>hinny-c</InlineCode> adds a dedicated <InlineCode>--profile c</InlineCode> (<InlineCode>panic = "unwind"</InlineCode>) and panic containment on close.
        </Item>
      </List>

      <H2 id="server">Operating hinny-server and replicas</H2>
      <P>
        <InlineCode>hinny-server</InlineCode> now supports multi-tenant deployments with bounded open handles, browser access, and Prometheus monitoring, while read replicas validate staged generations before publishing.
      </P>
      <Figure wide caption="Operational features added to hinny-server and hinny-replica in 0.4.0.">
        <DataTable
          wide
          words
          label="New hinny-server flags, routes, and replica improvements in 0.4.0"
          head={['Feature', 'Interface', 'Behaviour']}
          rows={[
            ['Idle & LRU eviction', '--idle-timeout, --max-open-namespaces', 'Closes idle namespaces and checkpoints memory; never evicts namespaces with in-flight requests'],
            ['CORS', '--cors-origin <origin|*>', 'Handles OPTIONS preflights (204) before auth; attaches Allow-Origin and Vary: Origin to all responses'],
            ['Prometheus metrics', 'GET /metrics (behind --token)', 'Exports request counts, durations, evictions, and open-namespace gauges without opening closed namespaces'],
            ['Inspection routes', '/explain, /verify, /versions, ?full=true', 'Available on both primaries and read replicas'],
            ['Staged replicas', 'hinny-replica sync', 'Opens and verifies incoming generations before replacing the live manifest or pruning old files'],
          ]}
        />
      </Figure>

      <H2 id="packages">Published packages</H2>
      <P>
        Starting with 0.4.0, Hinny publishes directly to crates.io (<InlineCode>hinny</InlineCode>, <InlineCode>hinny-json</InlineCode>, <InlineCode>hinny-replica</InlineCode>, <InlineCode>hinny-server</InlineCode>), PyPI (<InlineCode>cp311-abi3</InlineCode> wheels for macOS arm64/x86_64 and Linux x86_64/aarch64 plus sdist), and npm (prebuilt N-API 6 native addons for the same four platforms), with prebuilt <InlineCode>hinny-server</InlineCode> and <InlineCode>hinny-c</InlineCode> archives attached to GitHub Releases.
      </P>
      <Figure wide caption="Installing Hinny 0.4.0.">
        <CodeTabs tabs={INSTALL_SNIPPETS} />
      </Figure>

      <H2 id="upgrading">Compatibility and upgrading</H2>
      <List>
        <Item>
          Namespaces with no vector or only the legacy unnamed vector keep writing 0.3-compatible formats (Manifest Format 7/8, Segment v8/v9, Schema v2–5). Adding a named vector field evolves an existing 0.3 namespace in place.
        </Item>
        <Item>
          For <InlineCode>hinny-server</InlineCode> deployments using read replicas, upgrade replicas to 0.4 before creating multi-vector (Format 9) namespaces on the primary.
        </Item>
        <Item>
          Every release format (<InlineCode>v0.1</InlineCode> through <InlineCode>v0.4</InlineCode>) is kept as a committed fixture and verified on every test run. See the{' '}
          <Link to="/docs" {...stylex.props(link.inline, focus.ring)}>
            docs
          </Link>{' '}
          and{' '}
          <Link to="/news/$slug" params={{ slug: 'every-file-can-be-checked' }} {...stylex.props(link.inline, focus.ring)}>
            storage integrity post
          </Link>{' '}
          for format details.
        </Item>
      </List>
    </>
  )
}

export const release04: Post = {
  slug: 'hinny-0-4',
  title: 'Hinny 0.4: named vectors, server ops, and published packages',
  short: 'Hinny 0.4',
  date: '2026-11-29',
  category: 'Product',
  coat: 'sun',
  summary: 'Named multi-vector documents (Segment v10), offset pagination, full-document fetches, hinny-server eviction/CORS/metrics, and the first published packages on crates.io, PyPI, and npm.',
  lede: 'Hinny 0.4 brings multiple named vector fields per document, operational controls for hinny-server, dozens of correctness fixes, and prebuilt packages across Rust, Python, and Node.js.',
  Cover: () => (
    <Cover
      coat="sun"
      lines={[
        ['release', '0.4.0'],
        ['vector fields', 'up to 255 / doc'],
        ['segment format', 'v10 (EXTS + VECS)'],
        ['packages', 'crates.io · PyPI · npm'],
        ['0.3 namespaces', 'read & evolve in place'],
      ]}
    />
  ),
  Body,
}
