import { describe, it, expect, vi, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { useLibraryStore } from './library'
import type { Download } from '../types'

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }))
vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }))

function item(id: number): Download {
  return { id, status: 'completed', file_path: `/videos/${id}.mp4` } as Download
}

describe('library store — remove from list', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    invokeMock.mockReset()
  })

  it('removes only the library entries and never touches the files', async () => {
    invokeMock.mockImplementation(async (cmd: string) => {
      if (cmd === 'remove_from_library') return 2
      if (cmd === 'list_library') return [item(3)]
      throw new Error(`unexpected command: ${cmd}`)
    })
    const store = useLibraryStore()
    store.items = [item(1), item(2), item(3)]
    store.toggleSelect(1)
    store.toggleSelect(2)

    await store.removeSelectedFromList()

    expect(invokeMock).toHaveBeenCalledWith('remove_from_library', { ids: [1, 2] })
    expect(invokeMock).not.toHaveBeenCalledWith('delete_file', expect.anything())
    expect(store.selectionCount).toBe(0)
    expect(store.items.map(d => d.id)).toEqual([3])
  })

  it('does nothing when nothing is selected', async () => {
    const store = useLibraryStore()
    await store.removeSelectedFromList()
    expect(invokeMock).not.toHaveBeenCalled()
  })
})
