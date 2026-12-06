import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { assertProductionReady, channelPromotion, createProductionManifest, prepareProductionBuild, productionRelease, verifyPublishedSource } from './release-production.mjs'

const configuration = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'))
const distribution = JSON.parse(readFileSync('src/shared/releaseDistribution.json', 'utf8'))

test('production tags use semantic versions and isolate preview/stable channels', () => {
  assert.deepEqual(productionRelease('v2.0.0'), { channel: 'stable', version: '2.0.0', tag: 'v2.0.0' })
  assert.deepEqual(productionRelease('v2.0.0-alpha.2'), { channel: 'alpha', version: '2.0.0-alpha.2', tag: 'v2.0.0-alpha.2' })
  for (const tag of ['v1.0.2', 'ink-test-v0.1.1', 'v2026-12-06', 'v02.0.0', 'v2.00.0', 'v2.0', 'v2.0.0-alpha.0', 'v2.0.0-alpha.01', 'v2.0.0-beta.1', 'v2.0.0+build.1', 'alpha-v2.0.0-alpha.1', 'main']) {
    assert.throws(() => productionRelease(tag))
  }
})

test('official profile enables updates, publishes owned links and preserves application identity', () => {
  const input = { repository: distribution.repository, tag: 'v2.0.0' }
  const originalVersion = configuration.version
  const profile = prepareProductionBuild(input, configuration, distribution)
  assert.equal(profile.config.identifier, 'io.mamahuhu.ink')
  assert.equal(profile.config.productName, 'Ink')
  assert.equal(profile.config.version, '2.0.0')
  assert.equal(profile.config.bundle.createUpdaterArtifacts, true)
  assert.equal(profile.config.plugins.updater.pubkey, distribution.publicKey)
  assert.deepEqual(profile.config.plugins.updater.endpoints, [`${distribution.feedBaseUrl}/stable/latest.json`])
  assert.match(profile.env.VITE_INK_FIRST_LAUNCH_DOCS_URL, /\/blob\/main\/site\/start\/first-launch\.md$/u)
  assert.throws(() => prepareProductionBuild({ ...input, repository: 'mamahuhu-io/ink-release-test' }, configuration, distribution))
  assert.equal(configuration.version, originalVersion)
})

test('unresolved third-party obligations block production builds and publication', () => {
  assert.throws(() => assertProductionReady({ blockers: [{ id: 'unresolved-dependency-rights', status: 'unresolved' }] }), /unresolved-dependency-rights/u)
  assert.doesNotThrow(() => assertProductionReady({ blockers: [] }))
  assert.throws(() => assertProductionReady({}), /review/u)
})

test('native update payloads use production URLs and never the legacy latest.json asset', () => {
  const assets = ['macos-arm64/Ink.app.tar.gz', 'macos-x64/Ink.app.tar.gz', 'windows-x64/Ink.exe', 'linux-x64/Ink.AppImage']
    .flatMap(path => [{ path, contents: 'payload' }, { path: `${path}.sig`, contents: 'signature' }])
  const release = productionRelease('v2.0.0')
  const manifest = createProductionManifest(release, assets, distribution, '2026-12-06T00:00:00Z')
  assert.equal(Object.keys(manifest.platforms).length, 4)
  assert.equal(manifest.version, '2.0.0')
  assert.match(manifest.platforms['darwin-aarch64'].url, /\/mamahuhu-io\/ink\/releases\/download\/v2.0.0\/macos-arm64--Ink.app.tar.gz$/u)
  assert.throws(() => createProductionManifest(release, assets.slice(2), distribution))
  assert.throws(() => createProductionManifest(release, assets.map(asset => asset.path.endsWith('.sig') ? { ...asset, contents: '' } : asset), distribution))
})

test('channel promotion cannot roll back or repeat an already current version', () => {
  assert.equal(channelPromotion('2.0.1', '2.0.0'), true)
  assert.equal(channelPromotion('2.0.0', '2.0.0'), false)
  assert.equal(channelPromotion('2.0.0', '2.0.1'), false)
  assert.equal(channelPromotion('2.0.0-alpha.2', '2.0.0-alpha.1'), true)
  assert.equal(channelPromotion('2.0.0-alpha.1', '2.0.0'), false)
  assert.equal(channelPromotion('2.0.0', undefined), true)
  assert.throws(() => channelPromotion('2.0.0', 'malformed'))
})

test('retries only reuse a published release from the same source', () => {
  const source = { repository: distribution.repository, tag: 'v2.0.0', commit: 'abc123' }
  assert.doesNotThrow(() => verifyPublishedSource(source, { ...source }))
  assert.throws(() => verifyPublishedSource(source, { ...source, commit: 'different' }))
})

test('application source versions agree before release preparation', () => {
  const frontend = JSON.parse(readFileSync('package.json', 'utf8'))
  const cargo = readFileSync('src-tauri/Cargo.toml', 'utf8')
  assert.equal(productionRelease(`v${frontend.version}`).version, frontend.version)
  assert.equal(configuration.version, frontend.version)
  assert.equal(cargo.match(/^version = "([^"]+)"$/mu)?.[1], frontend.version)
})
