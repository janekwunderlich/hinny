import * as stylex from '@stylexjs/stylex'
import { Link } from '#/components/Link'
import { focus, frame, link, text } from '#/components/styles'
import { colors, media, sizes, space, type } from '../tokens.stylex'
import { DocsSearch } from './DocsSearch'
import { articles, quickstart, type Doc } from './content'

const pages = [quickstart, ...articles]
const groups = ['Get started', 'Guides', 'Reference'] as const
const styles = stylex.create({
  layout: {
    display: 'grid', alignItems: 'start', gap: space.x8,
    gridTemplateColumns: { default: '214px minmax(0, 1fr) 152px', [media.tablet]: 'minmax(0, 1fr)' },
    paddingBlock: { default: space.block, [media.tablet]: space.x5 },
  },
  rail: { display: { default: 'block', [media.tablet]: 'none' }, position: 'sticky', top: '80px', maxHeight: 'calc(100dvh - 96px)', overflowY: 'auto', padding: space.x1 },
  directory: { display: 'grid', gap: space.x5, alignContent: 'start', position: { default: 'sticky', [media.tablet]: 'static' }, top: '80px', maxHeight: { default: 'calc(100dvh - 96px)', [media.tablet]: 'none' }, overflowY: 'auto', padding: space.x1 },
  desktopNav: { display: { default: 'block', [media.tablet]: 'none' } },
  mobile: { display: { default: 'none', [media.tablet]: 'block' }, borderBottom: `1px solid ${colors.line}`, paddingBottom: space.x4 },
  toggle: { cursor: 'pointer', fontSize: type.small, color: colors.fg },
  nav: { display: 'grid', gap: space.x5 },
  mobileNav: { marginTop: space.x4 },
  group: { display: 'grid', gap: space.x1 },
  label: { fontSize: type.meta, fontWeight: 600, color: colors.fg, marginBottom: space.x1 },
  item: { display: 'block', fontSize: type.small, paddingBlock: space.x1, paddingInline: space.x2, overflowWrap: 'anywhere' },
  pageLink: { borderInlineStartWidth: '2px', borderInlineStartStyle: 'solid', borderInlineStartColor: 'transparent' },
  active: { borderInlineStartColor: colors.fg, color: colors.fg, fontWeight: 600 },
  article: { minWidth: 0, width: '100%', maxWidth: sizes.prose, justifySelf: 'center' },
  head: { display: 'grid', gap: space.x3, paddingBottom: space.x8 },
  section: { display: 'grid', gridTemplateColumns: 'minmax(0, 1fr)', gap: space.x4, paddingBlock: space.x6, borderTop: `1px solid ${colors.line}` },
  next: { display: 'grid', justifyItems: 'start', gap: space.x2, paddingBlock: space.x5, borderTop: `1px solid ${colors.line}` },
})

function DocNav({ page }: { page: Doc }) {
  return (
    <nav aria-label="Documentation" {...stylex.props(styles.nav)}>
      {groups.map(group => {
        const docs = pages.filter(doc => doc.group === group)
        return <div key={group} {...stylex.props(styles.group)}>
          <p {...stylex.props(styles.label)}>{group}</p>
          {docs.map(doc => {
            const active = doc.slug === page.slug
            const destination = doc.slug ? { to: '/docs/$slug' as const, params: { slug: doc.slug } } : { to: '/docs' as const }
            return <Link key={doc.slug} {...destination} activeOptions={{ exact: true }} aria-current={active ? 'page' : undefined}
              {...stylex.props(link.quiet, styles.item, styles.pageLink, active && styles.active, focus.ringOnly)}>{doc.title}</Link>
          })}
        </div>
      })}
    </nav>
  )
}

function OnThisPage({ page }: { page: Doc }) {
  return <nav aria-label="On this page" {...stylex.props(styles.group)}>
    <p {...stylex.props(styles.label)}>On this page</p>
    {page.sections.map(({ id, title }) => <a key={id} href={`#${id}`} {...stylex.props(link.quiet, styles.item, focus.ring)}>{title}</a>)}
  </nav>
}

export function DocsPage({ page }: { page: Doc }) {
  const next = pages[pages.indexOf(page) + 1]
  return <div {...stylex.props(frame.page, styles.layout)}>
    <aside {...stylex.props(styles.directory)}>
      <DocsSearch />
      <div {...stylex.props(styles.desktopNav)}><DocNav page={page} /></div>
      <details key={page.slug} {...stylex.props(styles.mobile)}>
        <summary {...stylex.props(styles.toggle, focus.ring)}>Browse documentation</summary>
        <div {...stylex.props(styles.nav, styles.mobileNav)}><DocNav page={page} /><OnThisPage page={page} /></div>
      </details>
    </aside>
    <article {...stylex.props(styles.article)}>
      <header {...stylex.props(styles.head)}>
        <p {...stylex.props(text.eyebrow)}>{page.group}</p>
        <h1 {...stylex.props(text.h1)}>{page.title}</h1>
        <p {...stylex.props(text.lede)}>{page.description}</p>
      </header>
      {page.sections.map(({ id, title, body }) => <section key={id} id={id} aria-labelledby={`${id}-h`} {...stylex.props(styles.section)}>
        <h2 id={`${id}-h`} {...stylex.props(text.h3)}>{title}</h2>
        {body}
      </section>)}
      {next && <footer {...stylex.props(styles.next)}>
        <span {...stylex.props(text.meta)}>Next</span>
        <Link to="/docs/$slug" params={{ slug: next.slug }} {...stylex.props(link.inline, focus.ring)}>{next.title}</Link>
      </footer>}
    </article>
    <aside {...stylex.props(styles.rail)}><OnThisPage page={page} /></aside>
  </div>
}
