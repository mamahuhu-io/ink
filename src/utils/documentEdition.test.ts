import { describe, expect, it } from 'vitest'
import edition from '../shared/documentEdition.json'
import configuration from '../../src-tauri/tauri.conf.json'
import distribution from '../shared/releaseDistribution.json'

describe('local document edition distribution', () => {
  it('configures trusted Ink updates while allowing unsigned community builds', () => {
    expect(edition.updatesEnabled).toBe(true)
    expect(configuration.bundle.createUpdaterArtifacts).toBe(false)
    expect(configuration.plugins.updater.pubkey).toBe(distribution.publicKey)
    expect(configuration.plugins.updater.endpoints).toEqual([`${distribution.feedBaseUrl}/stable/latest.json`])
    expect(configuration.plugins.updater.endpoints[0]).not.toContain('/releases/latest/download/latest.json')
  })
})
