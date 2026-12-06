import { readFileSync } from 'node:fs'
import {
  buildStableDownloadRedirectPage,
  extractStableDownloadTargets,
  extractStableDownloadTargetsFromReleases,
  resolveStableDownloadTargets,
} from './releaseDownloadPage'

describe('official production release workflow', () => {
  function workflow(): string {
    return readFileSync('.github/workflows/release-production.yml', 'utf8')
  }

  it('collects separate Silicon and Intel installers and signed update archives', () => {
    const release = workflow()
    expect(release).toContain('target: aarch64-apple-darwin')
    expect(release).toContain('label: macos-arm64')
    expect(release).toContain('target: x86_64-apple-darwin')
    expect(release).toContain('label: macos-x64')
    expect(release).toContain('staged/$BUILD_LABEL--Ink.app.tar.gz')
    expect(release).toContain('staged/$BUILD_LABEL--Ink.app.tar.gz.sig')
    expect(release).toContain('staged/$BUILD_LABEL--Ink.dmg')
  })

  it('prepares the official identity and update channel before packaging', () => {
    const release = workflow()
    expect(release).toMatch(/RELEASE_TAG: \$\{\{ github\.ref_name \}\}/u)
    expect(release).toContain('node scripts/release-production.mjs prepare')
    expect(release).toContain('node scripts/release-production.mjs rust-env >> "$GITHUB_ENV"')
    expect(release.indexOf('node scripts/release-production.mjs prepare'))
      .toBeLessThan(release.indexOf('pnpm tauri build'))
  })

  it('requires signed update payloads on every platform and notarization on macOS', () => {
    const release = workflow()
    expect(release).toMatch(/TAURI_SIGNING_PRIVATE_KEY: \$\{\{ secrets\.TAURI_SIGNING_PRIVATE_KEY \}\}/u)
    expect(release).toContain('staged/windows-x64--Ink.exe.sig')
    expect(release).toContain('staged/linux-x64--Ink.AppImage.sig')
    expect(release).toContain("if: runner.os == 'macOS'")
    expect(release).toContain('codesign --verify --deep --strict')
    expect(release).toContain('xcrun stapler validate')
    expect(release).toContain('spctl --assess --type execute')
  })
})

describe('extractStableDownloadTargets', () => {
  it('returns stable downloads for each supported desktop platform when present', () => {
    expect(
      extractStableDownloadTargets({
        platforms: {
          'darwin-aarch64': {
            download_url: 'https://example.com/Ink-aarch64.dmg',
          },
          'darwin-x86_64': {
            download_url: 'https://example.com/Ink-x64.dmg',
          },
          'linux-x86_64': {
            download_url: 'https://example.com/Ink.AppImage',
          },
          'windows-x86_64': {
            url: 'https://example.com/Ink-setup.exe',
          },
        },
      }),
    ).toMatchObject({
      'darwin-aarch64': {
        label: 'macOS Apple Silicon',
        url: 'https://example.com/Ink-aarch64.dmg',
      },
      'darwin-x86_64': {
        label: 'macOS Intel',
        url: 'https://example.com/Ink-x64.dmg',
      },
      'linux-x86_64': {
        label: 'Linux AppImage',
        url: 'https://example.com/Ink.AppImage',
      },
      'windows-x86_64': {
        label: 'Windows',
        url: 'https://example.com/Ink-setup.exe',
      },
    })
  })
})

describe('buildStableDownloadRedirectPage', () => {
  it('builds a redirect page with platform-specific download links', () => {
    const html = buildStableDownloadRedirectPage({
      'darwin-aarch64': {
        buttonLabel: 'Download Ink for macOS Apple Silicon',
        label: 'macOS Apple Silicon',
        url: 'https://example.com/Ink-aarch64.dmg',
      },
      'darwin-x86_64': {
        buttonLabel: 'Download Ink for Intel Mac',
        label: 'macOS Intel',
        url: 'https://example.com/Ink-x64.dmg',
      },
      'windows-x86_64': {
        buttonLabel: 'Download Ink for Windows',
        label: 'Windows',
        url: 'https://example.com/Ink-setup.exe',
      },
    })

    expect(html).toContain('Ink Stable Download')
    expect(html).toContain('DOWNLOAD_TARGETS')
    expect(html).toContain('Download Ink for Windows')
    expect(html).toContain('Windows updater bundles are signed')
    expect(html).toContain('Authenticode publisher signing is added when configured')
    expect(html).toContain('Download Ink for macOS Apple Silicon')
    expect(html).toContain('Download Ink for Intel Mac')
    expect(html).toContain('hasMultipleMacDownloads')
    expect(html).toContain('Choose the Apple Silicon or Intel Mac download below.')
    expect(html).toContain('requiresWindowsInstallChoice')
    expect(html).toContain('ink-download-frame')
    expect(html).toContain('color-scheme: light dark')
    expect(html).toContain('@media (prefers-color-scheme: dark)')
    expect(html).toContain('background: var(--download-surface-page)')
  })

  it('starts platform downloads without navigating away from the download page', () => {
    const html = buildStableDownloadRedirectPage({
      'windows-x86_64': {
        buttonLabel: 'Download Ink for Windows',
        label: 'Windows',
        url: 'https://example.com/Ink-setup.exe',
      },
    })

    expect(html).toContain('name="ink-download-frame"')
    expect(html).toContain('target="ink-download-frame"')
    expect(html).toContain('sandbox="allow-downloads"')
    expect(html).toContain('startDownload(target)')
    expect(html).toContain('Company-managed devices may require IT approval')
    expect(html).not.toContain('window.location.replace')
  })

  it('builds a fallback page when no stable downloads exist yet', () => {
    const html = buildStableDownloadRedirectPage({})

    expect(html).toContain('Ink Stable Download Unavailable')
    expect(html).not.toContain('View release history')
    expect(html).not.toContain('https://tolaria.md/releases/')
    expect(html).not.toContain('https://refactoringhq.github.io/tolaria/')
    expect(html).not.toContain('DOWNLOAD_TARGETS')
  })
})

function fallbackReleasePayload() {
return [
    {
      prerelease: false,
      assets: [
        {
          name: 'Ink_x64.dmg',
          browser_download_url: 'https://example.com/Ink-x64.dmg',
        },
        {
          name: 'Ink-setup.exe',
          browser_download_url: 'https://example.com/Ink-setup.exe',
        },
        {
          name: 'Ink.AppImage',
          browser_download_url: 'https://example.com/Ink.AppImage',
        },
        {
          name: 'Ink.rpm',
          browser_download_url: 'https://example.com/Ink.rpm',
        },
      ],
    },
  ]
}

describe('resolveStableDownloadTargets', () => {
  it('falls back to stable release assets when latest.json is incomplete', () => {
    const latestPayload = {
      platforms: {
        'darwin-aarch64': {
          download_url: 'https://example.com/Ink-aarch64.dmg',
        },
      },
    }
    const releasesPayload = fallbackReleasePayload()

    expect(extractStableDownloadTargetsFromReleases(releasesPayload)).toMatchObject({
      'darwin-x86_64': {
        url: 'https://example.com/Ink-x64.dmg',
      },
      'linux-x86_64': {
        url: 'https://example.com/Ink.AppImage',
      },
      'linux-x86_64-rpm': {
        label: 'Linux RPM',
        url: 'https://example.com/Ink.rpm',
      },
      'windows-x86_64': {
        url: 'https://example.com/Ink-setup.exe',
      },
    })
    expect(resolveStableDownloadTargets(latestPayload, releasesPayload)).toMatchObject({
      'darwin-aarch64': {
        url: 'https://example.com/Ink-aarch64.dmg',
      },
      'darwin-x86_64': {
        url: 'https://example.com/Ink-x64.dmg',
      },
      'linux-x86_64': {
        url: 'https://example.com/Ink.AppImage',
      },
      'linux-x86_64-rpm': {
        label: 'Linux RPM',
        url: 'https://example.com/Ink.rpm',
      },
      'windows-x86_64': {
        url: 'https://example.com/Ink-setup.exe',
      },
    })
  })

  it('keeps AppImage as the Linux auto-download while exposing RPM manually', () => {
    const html = buildStableDownloadRedirectPage({
      'linux-x86_64': {
        buttonLabel: 'Download Ink AppImage for Linux',
        label: 'Linux AppImage',
        url: 'https://example.com/Ink.AppImage',
      },
      'linux-x86_64-rpm': {
        buttonLabel: 'Download Ink RPM for Linux',
        label: 'Linux RPM',
        url: 'https://example.com/Ink.rpm',
      },
    })

    expect(html).toContain('linux-x86_64-rpm')
    expect(html).toContain('Linux AppImage')
    expect(html).toContain('Linux RPM')
    expect(html).toContain("if (/Linux/i.test(userAgent) && !/Android/i.test(userAgent)) return 'linux-x86_64';")
  })
})


it('uses explicitly configured Ink release history without an upstream fallback', () => {
  const html = buildStableDownloadRedirectPage({}, 'https://example.com/ink/releases/')
  expect(html).toContain('href="https://example.com/ink/releases/"')
  expect(html).not.toContain('tolaria.md')
})
