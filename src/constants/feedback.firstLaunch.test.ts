import { afterEach, expect, it, vi } from 'vitest'

afterEach(() => { vi.unstubAllEnvs(); vi.resetModules() })

it('supports a direct first-launch guide when documentation is hosted as GitHub source', async () => {
  vi.stubEnv('VITE_INK_DOCS_URL', 'https://github.com/mamahuhu-io/ink/blob/main/site/index.md')
  vi.stubEnv('VITE_INK_FIRST_LAUNCH_DOCS_URL', 'https://github.com/mamahuhu-io/ink/blob/main/site/start/first-launch.md')
  const links = await import('./feedback')
  expect(links.INK_FIRST_LAUNCH_DOCS_URL).toBe('https://github.com/mamahuhu-io/ink/blob/main/site/start/first-launch.md')
})

it('retains the hosted documentation fallback', async () => {
  vi.stubEnv('VITE_INK_DOCS_URL', 'https://docs.example.test/ink/')
  vi.stubEnv('VITE_INK_FIRST_LAUNCH_DOCS_URL', '')
  const links = await import('./feedback')
  expect(links.INK_FIRST_LAUNCH_DOCS_URL).toBe('https://docs.example.test/ink/start/first-launch')
})
