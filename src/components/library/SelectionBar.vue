<script setup lang="ts">
import { confirm } from '@tauri-apps/plugin-dialog'
import { useLibraryStore } from '../../stores/library'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const libraryStore = useLibraryStore()

// ゴミ箱に入れる。あとから Finder で戻せるので確認は挟まない
function handleMoveToTrash() {
  libraryStore.deleteSelected(true)
}

// 完全に削除。元に戻せないので、件数を示して確認してから実行する
async function handleDeletePermanently() {
  const ok = await confirm(
    t('selection_bar.delete_permanently_confirm', { count: libraryStore.selectionCount }),
    {
      title: t('selection_bar.delete_permanently'),
      kind: 'warning',
      okLabel: t('selection_bar.delete_permanently'),
      cancelLabel: t('common.cancel'),
    },
  )
  if (ok) await libraryStore.deleteSelected(false)
}

// 一覧から外すだけ。ファイルは保存先に残る
function handleRemoveFromList() {
  libraryStore.removeSelectedFromList()
}
</script>

<template>
  <Transition name="slide">
    <div v-if="libraryStore.hasSelection"
         class="flex items-center gap-3 px-4 py-2 bg-[var(--color-accent)]/10 border-b border-[var(--color-separator)]">
      <span class="text-sm font-medium">
        {{ t('selection_bar.selected', { count: libraryStore.selectionCount }) }}
      </span>
      <button @click="libraryStore.toggleSelectAll"
              class="text-xs px-2 py-1 rounded hover:bg-neutral-200 dark:hover:bg-neutral-700">
        {{ libraryStore.isAllSelected ? t('selection_bar.cancel') : t('library.filter_all') }}
      </button>
      <div class="flex-1" />
      <!-- 確認の段階は挟まず、最初から並べる。並びは「ファイルを残す操作」を左端に置き、ファイルを消す操作ほど右へ。完全に削除だけを赤で目立たせる -->
      <span class="text-xs text-neutral-600 dark:text-neutral-300">{{ t('selection_bar.confirm_hint') }}</span>
      <button @click="handleRemoveFromList"
              class="text-xs px-3 py-1 rounded border border-[var(--color-separator)] hover:bg-neutral-200 dark:hover:bg-neutral-700 transition-colors">
        {{ t('selection_bar.remove_from_list') }}
      </button>
      <button @click="handleMoveToTrash"
              class="text-xs px-3 py-1 rounded border border-orange-500 text-orange-600 dark:text-orange-400 hover:bg-orange-500/10 transition-colors">
        {{ t('selection_bar.move_to_trash') }}
      </button>
      <button @click="handleDeletePermanently"
              class="text-xs px-3 py-1 rounded bg-red-600 text-white hover:bg-red-700 transition-colors">
        {{ t('selection_bar.delete_permanently') }}
      </button>
      <button @click="libraryStore.clearSelection"
              class="text-xs px-2 py-1 rounded hover:bg-neutral-200 dark:hover:bg-neutral-700">
        {{ t('selection_bar.cancel') }}
      </button>
    </div>
  </Transition>
</template>

<style scoped>
.slide-enter-active,
.slide-leave-active {
  transition: all 0.2s ease;
}
.slide-enter-from,
.slide-leave-to {
  opacity: 0;
  transform: translateY(-100%);
}
</style>
