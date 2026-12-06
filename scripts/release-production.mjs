import { cpSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs'
import process from 'node:process'
import { fileURLToPath } from 'node:url'

const PRODUCTION_REPOSITORY = 'mamahuhu-io/ink'

export function productionRelease(tag) {
  if (typeof tag !== 'string' || !tag.startsWith('v')) throw new Error('Production tags must use vMAJOR.MINOR.PATCH or vMAJOR.MINOR.PATCH-alpha.N')
  const version = tag.slice(1)
  comparableVersion(version)
  return { channel: version.includes('-alpha.') ? 'alpha' : 'stable', version, tag }
}

export function assertProductionReady(review) {
  if (!review || !Array.isArray(review.blockers)) throw new Error('Third-party release review is missing or incomplete')
  const blocked = review.blockers.filter(item => item.status !== 'resolved')
  if (blocked.length) throw new Error(`Production release blocked: ${blocked.map(item => item.id).join(', ')}`)
}

export function prepareProductionBuild({ repository, tag }, configuration, distribution) {
  if (repository !== PRODUCTION_REPOSITORY || distribution.repository !== PRODUCTION_REPOSITORY) {
    throw new Error('Official builds are restricted to mamahuhu-io/ink')
  }
  const release = productionRelease(tag)
  const publicKeyLines = Buffer.from(distribution.publicKey ?? '', 'base64').toString().trim().split('\n')
  if (!publicKeyLines[0]?.startsWith('untrusted comment:') || Buffer.from(publicKeyLines[1] ?? '', 'base64').length !== 42) {
    throw new Error('Production updater public key is invalid')
  }
  if (distribution.feedBaseUrl !== 'https://raw.githubusercontent.com/mamahuhu-io/ink/main/.github/update-channel/ink-v2') {
    throw new Error('Production updates must use the separate ink-v2 feed')
  }
  if (configuration.identifier !== distribution.identifier || distribution.identifier !== 'io.mamahuhu.ink') {
    throw new Error('Production identity must match the source configuration')
  }
  const config = structuredClone(configuration)
  config.productName = distribution.productName
  config.version = release.version
  config.bundle.createUpdaterArtifacts = true
  config.plugins.updater = {
    ...config.plugins.updater,
    pubkey: distribution.publicKey,
    endpoints: [`${distribution.feedBaseUrl}/${release.channel}/latest.json`],
  }
  return { config, release, env: { ...distribution.links } }
}

export function createProductionManifest(release, assets, distribution, publishedAt = new Date().toISOString()) {
  const targets = [
    ['darwin-aarch64', 'macos-arm64/', '.app.tar.gz'],
    ['darwin-x86_64', 'macos-x64/', '.app.tar.gz'],
    ['windows-x86_64', 'windows-x64/', '.exe'],
    ['linux-x86_64', 'linux-x64/', '.AppImage'],
  ]
  const entries = targets.map(([platform, prefix, suffix]) => {
    const payloads = assets.filter(asset => asset.path.startsWith(prefix) && asset.path.endsWith(suffix))
    if (payloads.length !== 1 || !payloads[0].contents.length) throw new Error(`Expected one nonempty payload for ${platform}`)
    const payload = payloads[0]
    const signatures = assets.filter(asset => asset.path === `${payload.path}.sig`)
    if (signatures.length !== 1 || !String(signatures[0].contents).trim()) throw new Error(`Missing signature for ${platform}`)
    return [platform, {
      signature: String(signatures[0].contents).trim(),
      url: `https://github.com/${distribution.repository}/releases/download/${release.tag}/${encodeURIComponent(payload.path.replaceAll('/', '--'))}`,
    }]
  })
  return { version: release.version, notes: `Ink ${release.version}`, pub_date: publishedAt, platforms: Object.fromEntries(entries) }
}

function comparableVersion(version) {
  const parts = version.split('-alpha.')
  const core = parts[0].split('.')
  const numbers = [...core, ...(parts.length === 2 ? [parts[1]] : [])]
  if (parts.length > 2 || core.length !== 3 || !numbers.every(part => /^(0|[1-9]\d*)$/u.test(part))) {
    throw new Error('Invalid semantic channel version')
  }
  const values = numbers.map(Number)
  if (!values.every(value => Number.isSafeInteger(value) && value <= 0xffff_ffff) || values[0] < 2
    || (parts.length === 2 && values[3] < 1)) throw new Error('Invalid semantic version number; official releases start at 2.0.0')
  return [...values.slice(0, 3), parts.length === 2 ? values[3] : Number.MAX_SAFE_INTEGER]
}

export function channelPromotion(nextVersion, previousVersion) {
  const next = comparableVersion(nextVersion)
  if (previousVersion === undefined) return true
  const previous = comparableVersion(previousVersion)
  const firstDifference = next.findIndex((value, index) => value !== previous.at(index))
  return firstDifference >= 0 && next.at(firstDifference) > previous.at(firstDifference)
}

export function verifyPublishedSource(expected, published) {
  if (expected.repository !== published.repository || expected.tag !== published.tag || expected.commit !== published.commit) {
    throw new Error('Published release source differs; refusing to reuse its metadata')
  }
}

function context() {
  const distribution = JSON.parse(readFileSync('src/shared/releaseDistribution.json', 'utf8'))
  if (process.env.GITHUB_REPOSITORY !== PRODUCTION_REPOSITORY || distribution.repository !== PRODUCTION_REPOSITORY) throw new Error('Wrong release repository')
  return { distribution, release: productionRelease(process.env.RELEASE_TAG) }
}

function prepare() {
  const { distribution } = context()
  assertProductionReady(JSON.parse(readFileSync('third-party/release-review.json', 'utf8')))
  const configuration = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'))
  const profile = prepareProductionBuild({ repository: process.env.GITHUB_REPOSITORY, tag: process.env.RELEASE_TAG }, configuration, distribution)
  writeFileSync('src-tauri/tauri.conf.json', `${JSON.stringify(profile.config, null, 2)}\n`)
  writeFileSync('src/shared/documentEdition.json', '{"updatesEnabled":true}\n')
  const cargo = readFileSync('src-tauri/Cargo.toml', 'utf8')
  writeFileSync('src-tauri/Cargo.toml', cargo.replace(/^version = "[^"]+"/mu, `version = "${profile.release.version}"`))
  writeFileSync('.env.production.local', `${Object.entries(profile.env).map(([key, value]) => `${key}=${JSON.stringify(value)}`).join('\n')}\n`)
}

function metadata() {
  const { distribution, release } = context()
  assertProductionReady(JSON.parse(readFileSync('third-party/release-review.json', 'utf8')))
  const assets = [
    { path: 'macos-arm64/Ink.app.tar.gz', contents: readFileSync('artifacts/macos-arm64--Ink.app.tar.gz') },
    { path: 'macos-arm64/Ink.app.tar.gz.sig', contents: readFileSync('artifacts/macos-arm64--Ink.app.tar.gz.sig') },
    { path: 'macos-x64/Ink.app.tar.gz', contents: readFileSync('artifacts/macos-x64--Ink.app.tar.gz') },
    { path: 'macos-x64/Ink.app.tar.gz.sig', contents: readFileSync('artifacts/macos-x64--Ink.app.tar.gz.sig') },
    { path: 'windows-x64/Ink.exe', contents: readFileSync('artifacts/windows-x64--Ink.exe') },
    { path: 'windows-x64/Ink.exe.sig', contents: readFileSync('artifacts/windows-x64--Ink.exe.sig') },
    { path: 'linux-x64/Ink.AppImage', contents: readFileSync('artifacts/linux-x64--Ink.AppImage') },
    { path: 'linux-x64/Ink.AppImage.sig', contents: readFileSync('artifacts/linux-x64--Ink.AppImage.sig') },
  ]
  if (!statSync('artifacts/macos-arm64--Ink.dmg').size || !statSync('artifacts/macos-x64--Ink.dmg').size) {
    throw new Error('Both production DMGs are required')
  }
  const manifest = createProductionManifest(release, assets, distribution)
  mkdirSync('release-output', { recursive: true })
  cpSync('artifacts', 'release-output', { recursive: true })
  if (release.channel === 'stable') writeFileSync('release-output/ink-v2-stable-latest.json', `${JSON.stringify(manifest, null, 2)}\n`)
  else writeFileSync('release-output/ink-v2-alpha-latest.json', `${JSON.stringify(manifest, null, 2)}\n`)
  writeFileSync('release-output/source.json', `${JSON.stringify({ repository: distribution.repository, tag: release.tag, commit: process.env.GITHUB_SHA }, null, 2)}\n`)
}

function promotion() {
  const { release } = context()
  const response = JSON.parse(readFileSync('channel-response.json', 'utf8'))
  const previous = response.content ? JSON.parse(Buffer.from(response.content, 'base64').toString()) : undefined
  const content = release.channel === 'stable'
    ? readFileSync('release-output/ink-v2-stable-latest.json')
    : readFileSync('release-output/ink-v2-alpha-latest.json')
  const next = JSON.parse(content.toString())
  if (next.version !== release.version) throw new Error('Published metadata version does not match the release tag')
  writeFileSync('channel-promotion.json', JSON.stringify({ shouldPromote: channelPromotion(next.version, previous?.version) }))
  writeFileSync('channel-request.json', JSON.stringify({
    message: `chore: promote Ink ${release.channel} ${release.version}`, branch: 'main', content: content.toString('base64'),
    ...(response.sha ? { sha: response.sha } : {}),
  }))
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const command = process.argv[2]
  if (command === 'prepare') prepare()
  else if (command === 'metadata') metadata()
  else if (command === 'promotion') promotion()
  else if (command === 'verify-published') verifyPublishedSource(JSON.parse(readFileSync('release-output/source.json', 'utf8')), JSON.parse(readFileSync('published-source.json', 'utf8')))
  else if (command === 'check') {
    context()
    assertProductionReady(JSON.parse(readFileSync('third-party/release-review.json', 'utf8')))
  } else if (command === 'outputs') {
    const { distribution, release } = context()
    process.stdout.write(`channel=${release.channel}\nmetadata_asset=${distribution.metadataAssets[release.channel]}\n`)
  } else if (command === 'rust-env') {
    const { distribution } = context()
    process.stdout.write(`INK_RELEASES_API_URL=https://api.github.com/repos/${distribution.repository}/releases\nINK_RELEASES_BASE_URL=${distribution.feedBaseUrl}\nINK_RELEASE_NOTES_URL=https://github.com/${distribution.repository}/releases\n`)
  } else throw new Error('Unknown production release command')
}
