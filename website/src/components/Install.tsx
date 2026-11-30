import * as stylex from '@stylexjs/stylex'
import { useRef, useState } from 'react'
import { GITHUB_URL, INSTALL, INSTALL_TABS } from '#/data/site'
import { colors, fonts, radii, sizes, space, type } from '../tokens.stylex'
import { Chevron, button } from './Button'
import { CodeTabs, Copy } from './CodeBlock'
import { ExternalLink, Link } from './Link'
import { P } from './Prose'
import { Segmented } from './Segmented'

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
})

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
      <div {...stylex.props(styles.command)}>
        <code key={chosen.name} {...stylex.props(styles.code)}>
          <span {...stylex.props(styles.dollar)}>$ </span>
          <span ref={ref}>{chosen.command.replaceAll('\n', ' && ')}</span>
        </code>
        <Copy from={() => ref.current} />
      </div>
    </div>
  )
}

export function InstallNotes() {
  return (
    <>
      <P>Install the Rust crate from crates.io, the Node.js package from npm, or the Python package from PyPI. Python wheels support Python 3.11 or later on macOS and Linux on x86_64 and ARM64. The Node.js package includes native binaries for the same architectures on macOS and glibc-based Linux. Building the C library or HTTP server from source requires Rust 1.89 or later.</P>
      <CodeTabs tabs={INSTALL_TABS} />
    </>
  )
}
