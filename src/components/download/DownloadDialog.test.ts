import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { i18n } from '../../i18n'
import DownloadDialog from './DownloadDialog.vue'

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }))
vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }))
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn(async () => () => {}) }))
vi.mock('@tauri-apps/api/path', () => ({ homeDir: vi.fn(async () => '/Users/me') }))
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }))

const info = {
  title: 'Big Buck Bunny', channel: 'Blender', site: 'Youtube', thumbnail_url: null,
  duration: 635, upload_date: '20141110', view_count: 1, chapters: [], formats: [],
  subtitle_languages: [], auto_subtitle_languages: [],
}

const defaultPreset = {
  id: 1, name: 'デフォルト', format: '', quality: '', output_dir: '',
  embed_thumbnail: true, embed_metadata: true, write_subs: false,
  embed_subs: false, embed_chapters: true, sponsorblock: false,
}

async function openDialog(fetchFormats: () => Promise<unknown>) {
  invokeMock.mockImplementation((cmd: string) => {
    if (cmd === 'fetch_formats') return fetchFormats()
    // With an empty list the store keeps creating the default preset and reloading
    if (cmd === 'list_presets') return Promise.resolve([defaultPreset])
    return Promise.resolve(null)
  })
  const wrapper = mount(DownloadDialog, {
    props: { url: 'https://www.youtube.com/watch?v=aqz-KE-bpKQ', open: false },
    global: { plugins: [i18n, createPinia()] },
  })
  await wrapper.setProps({ open: true })
  await flushPromises()
  return { wrapper, start: () => wrapper.get('[data-testid="start-download"]') }
}

describe('DownloadDialog — start button while video info is loading', () => {
  beforeEach(() => {
    invokeMock.mockReset()
  })

  it('says it is fetching instead of showing a dead start button', async () => {
    let resolveInfo: (value: unknown) => void = () => {}
    const { start } = await openDialog(() => new Promise((resolve) => { resolveInfo = resolve }))

    expect(start().text()).toBe(i18n.global.t('download_dialog.fetching'))
    expect(start().attributes('disabled')).toBeDefined()

    resolveInfo(info)
    await flushPromises()

    expect(start().text()).toBe(i18n.global.t('download_dialog.start'))
    expect(start().attributes('disabled')).toBeUndefined()
  })

  it('offers to start right away once a manual stream URL is entered', async () => {
    const { wrapper, start } = await openDialog(() => new Promise(() => {}))
    await wrapper.get('details input').setValue('https://example.com/master.m3u8')

    expect(start().text()).toBe(i18n.global.t('download_dialog.start'))
    expect(start().attributes('disabled')).toBeUndefined()
  })
})
