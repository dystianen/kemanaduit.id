import { describe, expect, it } from 'vitest'
import { routes } from '@/app/router'
import { findGuide, guides } from '@/features/guides/content'

describe('guide pages', () => {
  it('each has its own path, title and description, short enough for search results', () => {
    expect(new Set(guides.map((g) => g.path)).size).toBe(guides.length)
    expect(new Set(guides.map((g) => g.title)).size).toBe(guides.length)
    for (const g of guides) {
      expect(g.path).toMatch(/^\/[a-z0-9-]+$/)
      expect(g.title.length).toBeLessThanOrEqual(72)
      expect(g.description.length).toBeLessThanOrEqual(170)
      expect(g.faq.length).toBeGreaterThan(0)
    }
  })

  it('is routed in the app, so a visitor with the service worker still gets the page', () => {
    const paths = routes.map((r) => r.path)
    for (const g of guides) expect(paths).toContain(g.path)
  })

  it('is found with or without a trailing slash', () => {
    expect(findGuide('/catat-keuangan-telegram/')?.path).toBe('/catat-keuangan-telegram')
    expect(findGuide('/tidak-ada')).toBeUndefined()
  })
})
