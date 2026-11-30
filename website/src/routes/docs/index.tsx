import { createFileRoute, useLocation } from '@tanstack/react-router'
import { useEffect } from 'react'
import { announceOnly } from '#/announce'
import { DocsPage } from '#/docs/DocsPage'
import { quickstart } from '#/docs/content'
import { pageMeta } from '#/seo'

export const Route = createFileRoute('/docs/')({
  beforeLoad: announceOnly,
  head: () => ({ meta: pageMeta('Quickstart · Hinny Docs', quickstart.description, '/docs') }),
  component: Quickstart,
})

const legacySections = new Map([
  ['why', 'hybrid-search'], ['sparse', 'hybrid-search'],
  ['parts', 'architecture'], ['how', 'architecture'],
  ['api', 'python-api'], ['batches', 'updating-documents'],
  ['rag', 'retrieval'], ['memory', 'retrieval'],
])

function Quickstart() {
  const hash = useLocation({
    select: location => /^\/docs\/?$/.test(location.pathname) ? location.hash : '',
  })
  const navigate = Route.useNavigate()
  useEffect(() => {
    const slug = legacySections.get(hash)
    if (slug) void navigate({ to: '/docs/$slug', params: { slug }, hash, replace: true })
  }, [hash, navigate])
  return <DocsPage page={quickstart} />
}
