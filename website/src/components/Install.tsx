import * as stylex from '@stylexjs/stylex'
import { useRef, useState } from 'react'
import { Button, Menu, MenuItem, MenuTrigger, Popover } from 'react-aria-components'
import { C_DOWNLOADS, GITHUB_URL, INSTALL, INSTALL_TABS } from '#/data/site'
import { colors, fonts, radii, sizes, space, type } from '../tokens.stylex'
import { Caret, Chevron, button } from './Button'
import { CodeTabs, Copy } from './CodeBlock'
import { ExternalLink, Link } from './Link'
import { P } from './Prose'
import { Segmented } from './Segmented'
import { text } from './styles'

const styles = stylex.create({
  actions: { display: 'flex', flexWrap: 'wrap', justifyContent: 'center', gap: space.x3 },
  install: { display: 'grid', gridTemplateColumns: 'minmax(0, 1fr)', justifyItems: 'center', gap: space.x3, maxWidth: '100%', minWidth: 0 },
  command: {
    display: 'inline-flex',
    alignItems: 'center',
    gap: space.x3,
    minHeight: '44px',
    maxWidth: '100%',
    paddingInlineStart: space.x5,
    paddingInlineEnd: space.x2,
    borderRadius: radii.pill,
    backgroundColor: colors.surface,
    borderWidth: sizes.hair,
    borderStyle: 'solid',
    borderColor: colors.line,
  },
  code: { fontFamily: fonts.mono, fontSize: type.small, color: colors.fg, whiteSpace: 'pre', overflowX: 'auto', textAlign: 'left', minWidth: 0 },
  dollar: { color: colors.muted, userSelect: 'none' },
  archivePanel: { display: 'grid', justifyItems: 'start', gap: space.x3, paddingTop: space.x4, paddingInline: space.x5 },
  popover: { padding: space.x1, backgroundColor: colors.bg, borderRadius: radii.card, border: `1px solid ${colors.line}`, boxShadow: '0 8px 24px rgba(0,0,0,0.12)' },
  menu: { minWidth: '186px', outlineStyle: 'none' },
  archive: { display: 'block', paddingBlock: space.x2, paddingInline: space.x3, borderRadius: radii.small, fontSize: type.small, lineHeight: '22px', color: colors.fg, textDecorationLine: 'none', cursor: 'pointer', outlineStyle: 'none', backgroundColor: { default: 'transparent', ':hover': colors.raised, ':focus': colors.raised } },
})

function CDownloads() {
  return (
    <MenuTrigger>
      <Button {...button('outline')}>Download C library <Caret /></Button>
      <Popover placement="bottom start" {...stylex.props(styles.popover)}>
        <Menu aria-label="C library downloads by platform" {...stylex.props(styles.menu)}>
          {C_DOWNLOADS.map(({ platform, url }) => (
            <MenuItem key={url} href={url} {...stylex.props(styles.archive)}>{platform}</MenuItem>
          ))}
        </Menu>
      </Popover>
    </MenuTrigger>
  )
}

export function PrimaryAction() {
  return (
    <>
      <InstallCommand />
      <div {...stylex.props(styles.actions)}>
        <Link to="/docs" {...button('primary')}>
          Read the docs
          <Chevron />
        </Link>
        {GITHUB_URL ? (
          <ExternalLink href={GITHUB_URL} {...button('secondary')}>
            View on GitHub
            <Chevron />
          </ExternalLink>
        ) : (
          <Link to="/benchmarks" {...button('secondary')}>
            See the benchmarks
          </Link>
        )}
      </div>
    </>
  )
}

function InstallCommand() {
  const [current, setCurrent] = useState<string>(INSTALL[0].name)
  const ref = useRef<HTMLElement>(null)
  const chosen = INSTALL.find((t) => t.name === current) ?? INSTALL[0]
  return (
    <div {...stylex.props(styles.install)}>
      <Segmented label="Installation method" options={INSTALL.map((t) => ({ id: t.name, name: t.name }))} value={current} onChange={setCurrent} />
      {chosen.name === 'C' ? <CDownloads /> : <div {...stylex.props(styles.command)}>
        <code key={chosen.name} {...stylex.props(styles.code)}>
          <span {...stylex.props(styles.dollar)}>$ </span>
          <span ref={ref}>{chosen.command.replaceAll('\n', ' && ')}</span>
        </code>
        <Copy from={() => ref.current} />
      </div>}
    </div>
  )
}

export function InstallTabs() {
  const tabs = INSTALL_TABS.map(tab => tab.name === 'C' ? {
    ...tab,
    beforeCode: <div {...stylex.props(styles.archivePanel)}>
      <CDownloads />
      <p {...stylex.props(text.small)}>Extract the archive for <code>hinny.h</code> and <code>libhinny_c.a</code>. To build from source, run the commands below.</p>
    </div>,
  } : tab)
  return <CodeTabs tabs={tabs} />
}

export function InstallNotes() {
  return (
    <>
      <P>Install the Rust crate from crates.io, the Node.js package from npm, or the Python package from PyPI. Python wheels support Python 3.11 or later on macOS and Linux on x86_64 and ARM64. The Node.js package includes native binaries for the same architectures on macOS and glibc-based Linux. Building the C library or HTTP server from source requires Rust 1.89 or later.</P>
      <InstallTabs />
    </>
  )
}
