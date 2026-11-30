import * as stylex from '@stylexjs/stylex'
import { BookOpen, CornerDownLeft, FileText, Hash, Search, X } from 'lucide-react'
import { useEffect, useState } from 'react'
import { Autocomplete, Button, Dialog, DialogTrigger, Input, Menu, MenuItem, Modal, ModalOverlay, SearchField } from 'react-aria-components'
import { useNavigate } from '@tanstack/react-router'
import { INSTALL } from '#/data/site'
import { focus } from '#/components/styles'
import { colors, fonts, media, radii, sizes, space, type } from '../tokens.stylex'
import { apiEntries, articles, quickstart } from './content'

const pages = [quickstart, ...articles]

type Result = {
  slug: string
  hash?: string
  title: string
  context: string
  keywords: string
  kind: 'page' | 'section' | 'api'
}

const pageResults: Result[] = pages.map(page => ({
  slug: page.slug, title: page.title, context: page.group,
  keywords: `${page.slug} ${page.description}`, kind: 'page',
}))
const searchIndex: Result[] = [
  ...pageResults,
  ...pages.flatMap(page => page.sections.map(section => ({
    slug: page.slug, hash: section.id, title: section.title, context: page.title,
    keywords: section.id === 'install' ? INSTALL.map(option => option.name + ' ' + option.command).join(' ') : section.id, kind: 'section' as const,
  }))),
  ...apiEntries.flatMap(entry => entry.names.split(' ')
    .filter(name => !articles.some(page => page.slug === name))
    .map(name => ({
      slug: 'python-api', hash: entry.id, title: name, context: 'Python API',
      keywords: entry.id, kind: 'api' as const,
    }))),
]

function resultsFor(input: string) {
  const query = input.trim().toLowerCase().replace(/^(?:ns|docs|db|hinny)\./, '').replace(/\(\)$/, '')
  if (!query) return pageResults.filter(result => !result.slug || result.context === 'Guides' || result.slug === 'python-api')
  const words = query.split(/\s+/)
  const ranked = searchIndex.map(result => {
    const title = result.title.toLowerCase().replace(/\(\)$/, '')
    const terms = `${title} ${result.keywords} ${result.context}`.toLowerCase()
    let score = 0
    if (title === query) score = 4
    else if (title.startsWith(query)) score = 3
    else if (title.includes(query)) score = 2
    else if (words.every(word => terms.includes(word))) score = 1
    return { result, score }
  })
  return ranked.filter(match => match.score > 0).sort((a, b) => b.score - a.score).map(match => match.result)
}

const styles = stylex.create({
  trigger: {
    display: 'flex', width: '100%', alignItems: 'center', gap: space.x2, paddingInline: space.x3,
    minHeight: '38px', cursor: 'pointer', fontFamily: fonts.sans, fontSize: type.small,
    color: colors.muted, backgroundColor: { default: colors.surface, ':hover': colors.raised },
    borderWidth: sizes.hair, borderStyle: 'solid', borderColor: colors.line, borderRadius: radii.small,
  },
  shortcut: { marginInlineStart: 'auto', paddingInline: space.x1, lineHeight: '18px', fontFamily: fonts.sans, fontSize: type.micro, whiteSpace: 'nowrap', borderWidth: sizes.hair, borderStyle: 'solid', borderColor: colors.line, borderRadius: '4px', backgroundColor: colors.bg },
  overlay: {
    position: 'fixed', inset: 0, zIndex: 150, display: 'flex', justifyContent: 'center', alignItems: 'start',
    paddingInline: space.x3, paddingTop: { default: 'min(14dvh, 128px)', [media.phone]: space.x3 },
    backgroundColor: 'rgb(0 0 0 / 36%)',
  },
  modal: {
    width: '100%', maxWidth: '580px', backgroundColor: colors.bg, borderRadius: radii.card,
    borderWidth: sizes.hair, borderStyle: 'solid', borderColor: colors.lineStrong, boxShadow: '0 16px 64px rgb(0 0 0 / 20%)', overflow: 'hidden',
  },
  dialog: { outlineStyle: 'none', maxHeight: '75dvh', display: 'flex', flexDirection: 'column' },
  head: { display: 'flex', alignItems: 'center', gap: space.x3, paddingInline: space.x4, borderBottomWidth: sizes.hair, borderBottomStyle: 'solid', borderBottomColor: colors.line },
  field: { display: 'flex', alignItems: 'center', gap: space.x3, flexGrow: 1, minWidth: 0, color: colors.muted },
  input: {
    width: '100%', minWidth: 0, height: '56px', padding: 0, appearance: 'none', '::-webkit-search-cancel-button': { WebkitAppearance: 'none' }, borderWidth: 0, outlineStyle: 'none',
    fontFamily: fonts.sans, fontSize: type.body, backgroundColor: 'transparent', color: colors.fg,
  },
  close: { display: 'grid', placeItems: 'center', flexShrink: 0, width: '32px', height: '32px', borderWidth: 0, borderRadius: radii.small, backgroundColor: { default: 'transparent', ':hover': colors.raised }, color: colors.muted, cursor: 'pointer' },
  list: { overflowY: 'auto', overscrollBehavior: 'contain', minHeight: 0, padding: space.x2, outlineStyle: 'none' },
  row: { display: 'flex', gap: space.x3, alignItems: 'center', minHeight: '48px', paddingInline: space.x3, paddingBlock: space.x2, color: colors.muted, borderRadius: radii.small, cursor: 'pointer', outlineStyle: 'none' },
  selected: { backgroundColor: colors.surface, color: colors.fg },
  resultText: { flexGrow: 1, minWidth: 0, display: 'grid', gap: '2px' },
  title: { fontFamily: fonts.sans, fontSize: type.small, color: colors.fg, fontWeight: 500 },
  api: { fontFamily: fonts.mono },
  context: { fontSize: type.micro, color: colors.muted },
  empty: { padding: space.x5, color: colors.muted, fontSize: type.small },
  footer: { display: { default: 'flex', [media.phone]: 'none' }, gap: space.x4, borderTopWidth: sizes.hair, borderTopStyle: 'solid', borderTopColor: colors.line, paddingBlock: space.x2, paddingInline: space.x4, color: colors.muted, fontSize: type.micro },
  key: { fontFamily: fonts.mono, fontSize: type.micro },
})

export function DocsSearch() {
  const [open, setOpen] = useState(false)
  const [mac, setMac] = useState(false)
  useEffect(() => {
    setMac(/Mac|iPad|iPhone/.test(navigator.platform))
    function shortcut(event: KeyboardEvent) {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k' && !event.altKey && !event.shiftKey) {
        event.preventDefault()
        if (!event.repeat) setOpen(value => !value)
      }
    }
    window.addEventListener('keydown', shortcut)
    return () => window.removeEventListener('keydown', shortcut)
  }, [])
  return <DialogTrigger isOpen={open} onOpenChange={setOpen}>
    <Button aria-label="Search docs" aria-keyshortcuts="Meta+K Control+K" {...stylex.props(styles.trigger, focus.ring)}>
      <Search size={16} aria-hidden /> Search docs <kbd aria-hidden {...stylex.props(styles.shortcut)}>{mac ? '⌘ K' : 'Ctrl K'}</kbd>
    </Button>
    <ModalOverlay isDismissable {...stylex.props(styles.overlay)}>
      <Modal {...stylex.props(styles.modal)}>
        <Dialog aria-label="Search documentation" {...stylex.props(styles.dialog)}>
          {({ close }) => <SearchResults close={close} />}
        </Dialog>
      </Modal>
    </ModalOverlay>
  </DialogTrigger>
}

function SearchResults({ close }: { close: () => void }) {
  const [query, setQuery] = useState('')
  const navigate = useNavigate()
  const results = resultsFor(query)
  function openResult(result: Result) {
    close()
    if (result.slug) void navigate({ to: '/docs/$slug', params: { slug: result.slug }, hash: result.hash })
    else void navigate({ to: '/docs', hash: result.hash })
  }
  return <>
    <Autocomplete inputValue={query} onInputChange={setQuery}>
      <div {...stylex.props(styles.head)} onKeyDownCapture={event => {
        if (event.key === 'Escape' && !event.nativeEvent.isComposing) {
          event.preventDefault()
          event.stopPropagation()
          close()
        }
      }}>
        <SearchField aria-label="Search docs" {...stylex.props(styles.field)}>
          <Search size={20} aria-hidden />
          <Input autoFocus placeholder="Search pages, sections, and methods…" {...stylex.props(styles.input)} />
        </SearchField>
        <Button onPress={close} aria-label="Close search" {...stylex.props(styles.close, focus.ring)}><X size={16} /></Button>
      </div>
      <Menu aria-label="Search results" items={results} {...stylex.props(styles.list)}
        renderEmptyState={() => <p {...stylex.props(styles.empty)}>No results for “{query.trim()}”.</p>}>
        {result => <MenuItem id={`${result.slug}/${result.hash ?? ''}/${result.title}`} textValue={result.title} onAction={() => openResult(result)}
          className={({ isFocused, isHovered }) => stylex.props(styles.row, (isFocused || isHovered) && styles.selected).className ?? ''}>
          {({ isFocused }) => <>
            {result.kind === 'page' ? <BookOpen size={16} /> : result.kind === 'api' ? <FileText size={16} /> : <Hash size={16} />}
            <span {...stylex.props(styles.resultText)}>
              <span {...stylex.props(styles.title, result.kind === 'api' && styles.api)}>{result.title}</span>
              <span {...stylex.props(styles.context)}>{result.context}</span>
            </span>
            {isFocused && <CornerDownLeft size={14} aria-hidden />}
          </>}
        </MenuItem>}
      </Menu>
    </Autocomplete>
    <div aria-hidden {...stylex.props(styles.footer)}>
      <span><kbd {...stylex.props(styles.key)}>↑ ↓</kbd> Navigate</span>
      <span><kbd {...stylex.props(styles.key)}>↵</kbd> Open</span>
      <span><kbd {...stylex.props(styles.key)}>Esc</kbd> Close</span>
    </div>
  </>
}
