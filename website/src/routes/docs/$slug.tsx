import { createFileRoute, notFound } from '@tanstack/react-router'
import { announceOnly } from '#/announce'
import { DocsPage } from '#/docs/DocsPage'
import { articles } from '#/docs/content'
import { pageMeta } from '#/seo'

export const Route = createFileRoute('/docs/$slug')({
  beforeLoad: announceOnly,
  loader: ({ params }) => {
    const page = articles.find(article => article.slug === params.slug)
    if (!page) throw notFound()
    return { title: page.title, description: page.description }
  },
  head: ({ loaderData, params }) => loaderData ? {
    meta: pageMeta(`${loaderData.title} · Hinny Docs`, loaderData.description, `/docs/${params.slug}`),
  } : {},
  component: Article,
})

function Article() {
  const { slug } = Route.useParams()
  const page = articles.find(article => article.slug === slug)
  if (!page) throw notFound()
  return <DocsPage key={slug} page={page} />
}
