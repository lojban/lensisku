import { computed, onMounted, shallowRef, watch, type Ref } from 'vue'
import { useRoute } from 'vue-router'
import { parseSourceView, sourceView } from '@/utils/routeQuery'

const viewKey = 'lensisku:lastSourceView'

// Track completed Home and Activity navigations, including history traversal and
// query-only changes. A detail route never replaces the last source selection.
export function useLastSourceView(home: Ref<string>) {
  const route = useRoute()
  const lastView = shallowRef<ReturnType<typeof sourceView>>(null)

  onMounted(() => {
    try {
      lastView.value = parseSourceView(sessionStorage.getItem(viewKey))
    } catch {
      // Keep tracking in memory if storage is unavailable.
    }
    watch(
      () => sourceView(home.value, route.path, route.query),
      (view) => {
        if (!view) return
        lastView.value = view
        try {
          sessionStorage.setItem(viewKey, JSON.stringify(view))
        } catch {
          // Private browsing or quota limits can prevent writes.
        }
      },
      { immediate: true }
    )
  })

  return computed(() => ({
    path: home.value + (lastView.value?.activity ? '/activity' : ''),
    query: lastView.value?.query,
  }))
}
