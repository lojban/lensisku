import { computed, ref } from 'vue'

/** Resumed answers count toward lesson completion. Only new reviews earn XP. */
export function useStudyCredit() {
  const resumed = ref(0)
  const committed = ref(0)
  const answered = computed(() => resumed.value + committed.value)

  function restore(previous: number) {
    resumed.value = previous
  }

  function record() {
    committed.value += 1
  }

  async function save(review: () => Promise<unknown>) {
    await review()
    record()
  }

  return { answered, committed, restore, record, save }
}
