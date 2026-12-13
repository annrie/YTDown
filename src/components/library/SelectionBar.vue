<script setup lang="ts">
import { ref } from 'vue'
import { useLibraryStore } from '../../stores/library'
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
const libraryStore = useLibraryStore()
const showDeleteConfirm = ref(false)

// ファイルを消す（toTrash: true ならゴミ箱、false なら完全に削除）
function handleDelete(toTrash: boolean) {
  libraryStore.deleteSelected(toTrash)
  showDeleteConfirm.value = false
}

// 一覧から外すだけ。ファイルは保存先に残る
function handleRemoveFromList() {
  libraryStore.removeSelectedFromList()
  showDeleteConfirm.value = false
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
      <button @click="libraryStore.clearSelection"
              class="text-xs px-2 py-1 rounded hover:bg-neutral-200 dark:hover:bg-neutral-700">
        {{ t('selection_bar.cancel') }}
      </button>
      <div class="flex-1" />
      <template v-if="!showDeleteConfirm">
        <button @click="showDeleteConfirm = true"
                class="text-xs px-3 py-1 rounded bg-red-500 text-white hover:bg-red-600 transition-colors">
          {{ t('common.delete') }}
        </button>
      </template>
      <template v-else>
        <!-- 並びは「ファイルを残す操作」を左端に置き、ファイルを消す操作ほど右へ。完全に削除だけを赤で目立たせる -->
        <span class="text-xs text-neutral-500">{{ t('selection_bar.confirm_hint') }}</span>
        <button @click="handleRemoveFromList"
                class="text-xs px-3 py-1 rounded border border-[var(--color-separator)] hover:bg-neutral-200 dark:hover:bg-neutral-700 transition-colors">
          {{ t('selection_bar.remove_from_list') }}
        </button>
        <button @click="handleDelete(true)"
                class="text-xs px-3 py-1 rounded border border-orange-500 text-orange-600 dark:text-orange-400 hover:bg-orange-500/10 transition-colors">
          {{ t('selection_bar.move_to_trash') }}
        </button>
        <button @click="handleDelete(false)"
                class="text-xs px-3 py-1 rounded bg-red-600 text-white hover:bg-red-700 transition-colors">
          {{ t('selection_bar.delete_permanently') }}
        </button>
        <button @click="showDeleteConfirm = false"
                class="text-xs px-2 py-1 rounded hover:bg-neutral-200 dark:hover:bg-neutral-700">
          {{ t('common.cancel') }}
        </button>
      </template>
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
