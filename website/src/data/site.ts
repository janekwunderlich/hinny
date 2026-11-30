/** The few facts about the project's status that the whole site reads. Change them here, nowhere
 * else: every page, install snippet and link follows these. */

/** The product's name, as written in running text. */
export const NAME = 'Hinny'

/** The domain the site is served from. */
export const DOMAIN = 'hinny.dev'
export const SITE_URL = `https://${DOMAIN}`

/** True once a public package provides a working install. */
export const RELEASED: boolean = true

/** The public source repository: linked from the header, footer and docs. Empty hides every
 * GitHub link. */
export const GITHUB_URL: string = 'https://github.com/janekwunderlich/hinny'

const releaseTag = 'v0.4.0'
const clone = `git clone --branch ${releaseTag} --depth 1 ${GITHUB_URL}`
export const C_DOWNLOADS = [
  { platform: 'macOS · Apple silicon', target: 'darwin-arm64' },
  { platform: 'macOS · Intel', target: 'darwin-x86_64' },
  { platform: 'Linux · ARM64', target: 'linux-aarch64' },
  { platform: 'Linux · x86_64', target: 'linux-x86_64' },
].map(({ platform, target }) => ({
  platform,
  url: `${GITHUB_URL}/releases/download/${releaseTag}/hinny-c-hinny-${target}.tar.gz`,
}))
const pythonInstall = [
  { name: 'Python · uv', command: 'uv add hinny' },
  { name: 'Python · pip', command: 'pip install hinny' },
] as const

const nativeInstall = [
  { name: 'Rust', command: 'cargo add hinny' },
  { name: 'Node.js', command: 'npm install hinny' },
  { name: 'C', command: `${clone}\ncd hinny && cargo build --profile c -p hinny-c` },
  { name: 'HTTP server', command: `cargo install --git ${GITHUB_URL} --tag ${releaseTag} --profile server --locked hinny-server\nhinny-server --dir data --listen 127.0.0.1:7878` },
] as const

export const INSTALL = [...pythonInstall, ...nativeInstall] as const

export const INSTALL_TABS = [
  { name: 'Python', lang: 'shell' as const, code: `# In a uv project\n${pythonInstall[0].command}\n\n# Or in a virtual environment\n${pythonInstall[1].command}` },
  ...nativeInstall.map(({ name, command }) => ({ name, lang: 'shell' as const, code: command })),
]

/** The state every install slot shows while RELEASED is false. */
export const UNRELEASED = 'Alpha: builds from source'

/** True while the site is only an announcement that Hinny is coming: one page, no docs,
 * benchmarks or news, nothing to click through to. Set by building with VITE_ANNOUNCE=1
 * (`VITE_ANNOUNCE=1 pnpm build`); without it the whole site is built. */
export const ANNOUNCE: boolean = import.meta.env.VITE_ANNOUNCE === '1'
