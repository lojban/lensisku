<template>
  <div
    :class="[
      'w-full min-w-0 overflow-visible relative',
      !disableBorder
        ? 'bg-white border rounded-lg hover:border-blue-300 transition-colors shadow hover:shadow-none'
        : '',
      expandOnClick ? 'cursor-pointer' : '',
    ]"
    :data-definition-id="definitionId"
    @click="onCardActivate"
  >
    <span v-if="showSimilarityBadge" class="badge-definition-similarity">
      {{
        t('components.definitionCard.similarity', {
          percent: Math.round(definition.similarity * 100),
        })
      }}
    </span>
    <!-- Header Section -->
    <div :class="[showSimilarityBadge ? 'px-4 pb-4 pt-6' : 'p-4']">
      <div class="flex flex-col sm:flex-row justify-between items-start gap-4">
        <!-- Word and Type Info -->
        <div class="flex-1 w-full min-w-0 space-y-3">
          <!-- Compact Header Layout -->
          <div class="w-full flex flex-col gap-2">
            <!-- Main Content: title + primary actions -->
            <div class="flex flex-wrap items-center justify-between gap-2">
              <!-- Search-result collection item: the title opens the collection at this item (?item= scrolls to it and highlights it).
                   When the title is cut off with an ellipsis, the click shows the full text in a modal instead. -->
              <div
                v-if="isSearchCollectionItem && collectionItemTitle"
                class="w-auto min-w-0 max-w-[14rem] sm:max-w-[18rem] md:max-w-[22rem]"
              >
                <h2 ref="collectionItemTitleRef" class="link-heading-primary">
                  <RouterLink
                    v-if="collectionItemTitleLink"
                    :to="collectionItemTitleLink"
                    @click="onCollectionItemTitleClick"
                  >
                    {{ collectionItemTitle }}
                  </RouterLink>
                  <span v-else>{{ collectionItemTitle }}</span>
                </h2>
              </div>
              <div
                v-else-if="definition.definitionid"
                class="w-auto min-w-0 max-w-[14rem] sm:max-w-[18rem] md:max-w-[22rem]"
              >
                <h2 class="link-heading-primary">
                  <template v-if="definition.definitionid">
                    <template v-if="isValsiTruncated">
                      <span
                        class="cursor-pointer"
                        :title="t('components.definitionCard.clickToSeeFullWord')"
                        @click="showValsiModal = true"
                      >
                        {{ displayedValsi }}
                        <sup v-if="showDefinitionNumber" class="italic font-medium text-gray-600"
                          >#</sup
                        >
                      </span>
                    </template>
                    <RouterLink v-else :to="valsiDefinitionLink">
                      {{ definition.valsiword ?? definition.word }}
                      <sup v-if="showDefinitionNumber" class="italic font-medium text-gray-600">
                        #
                      </sup>
                    </RouterLink>
                  </template>
                </h2>
              </div>
              <div
                v-else-if="unboundTitle"
                class="w-auto min-w-0 max-w-[14rem] sm:max-w-[18rem] md:max-w-[22rem]"
              >
                <h2 class="link-heading-primary">
                  <RouterLink v-if="sourceCollectionLink" :to="sourceCollectionLink">
                    {{ unboundTitle }}
                  </RouterLink>
                  <span v-else>{{ unboundTitle }}</span>
                </h2>
              </div>
              <span
                v-if="definition.decomposition?.length"
                class="px-2 py-1 text-xs font-medium bg-amber-50 text-amber-800 rounded-full inline-flex items-center gap-0.5 flex-wrap"
              >
                <template v-for="(word, index) in definition.decomposition" :key="word">
                  <RouterLink
                    :to="{ path: `/valsi/${word.replace(/ /g, '_')}` }"
                    class="text-amber-800 hover:text-amber-900 hover:underline"
                  >
                    {{ word }}
                  </RouterLink>
                  <span
                    v-if="Number(index) < definition.decomposition.length - 1"
                    class="text-amber-600"
                    >+</span
                  >
                </template>
              </span>
              <span
                v-if="showEditButton && flashcard"
                :title="t('components.definitionCard.flashcardIndicatorTitle')"
                class="cursor-pointer"
                @click.stop="$emit('edit-item')"
              >
                <GalleryHorizontalIcon class="h-4 w-4 text-purple-600 hover:text-purple-800" />
              </span>
              <div
                v-if="
                  (definition.comment_count && definition.comment_count > 0) ||
                  (props.showVoteButtons && definition.definitionid)
                "
                class="flex items-center gap-2 flex-wrap"
              >
                <RouterLink
                  v-if="!disableDiscussionButton && definition.definitionid && definition.valsiid"
                  :to="definitionDiscussionLink"
                  class="ui-btn--toolbar inline-flex items-center gap-2"
                  :title="t('components.definitionCard.discussDefinitionButton')"
                >
                  <MessageSquarePlus v-if="!definition.comment_count" class="h-4 w-4 shrink-0" />
                  <MessageSquare v-else class="h-4 w-4 shrink-0" />
                  <span v-if="definition.comment_count" class="text-xs font-medium">
                    {{ definition.comment_count }}
                  </span>
                </RouterLink>
                <VoteButtons
                  v-if="props.showVoteButtons && definition.definitionid"
                  :definition-id="definition.definitionid"
                  :initial-score="definition.score"
                  :initial-user-vote="definition.user_vote"
                  @vote-change="() => {}"
                />
              </div>

              <div class="flex items-center gap-2 flex-wrap">
                <Button
                  v-if="showEditButton"
                  variant="toolbar"
                  class="inline-flex items-center gap-2"
                  :title="t('components.definitionCard.editItemTitle')"
                  @click.stop="$emit('edit-item')"
                >
                  <Pencil class="h-4 w-4 shrink-0" />
                  <span class="sr-only">{{ t('components.definitionCard.editButton') }}</span>
                </Button>
                <Button
                  v-if="canFindSimilar"
                  variant="toolbar"
                  class="inline-flex items-center gap-2"
                  :title="t('components.definitionCard.findSimilarTitle')"
                  @click.stop="findSimilar"
                >
                  <EqualApproximately class="h-4 w-4 shrink-0" />
                  <span class="sr-only">{{ t('components.definitionCard.findSimilarTitle') }}</span>
                </Button>
                <ClipboardButton
                  variant="toolbar"
                  :content="
                    (
                      definition.definition +
                      (definition.notes ? ' Notes: ' + definition.notes : '')
                    ).trim()
                  "
                  :title="t('components.definitionCard.copyTitle')"
                />
                <CollectionWidget
                  v-if="showCollectionWidget"
                  :definition-id="definition.definitionid"
                  :item-id="collectionItemId"
                  :is-collection-item="isCollectionItemCard"
                  :word="definition.valsiword ?? definition.word"
                  :definition-text="collectionDefinitionText"
                  :source-lang-id="definition.source_langid"
                  :target-lang-id="definition.langid ?? definition.lang_id"
                  :external-collections="collections"
                  @collection-updated="updateCollections"
                />
              </div>

              <div
                v-if="showReorderControls"
                class="btn-group ml-auto justify-end sm:justify-end w-auto flex-none"
                role="group"
              >
                <Button
                  variant="group-item"
                  :disabled="isFirstItem || isReordering"
                  class="ui-btn--toolbar inline-flex items-center gap-2"
                  :title="t('components.definitionCard.moveUpTitle')"
                  @click.stop="$emit('move-up')"
                >
                  <ArrowUp class="h-4 w-4 shrink-0" />
                  <span class="sr-only">{{ t('components.definitionCard.moveUpTitle') }}</span>
                </Button>
                <Button
                  variant="group-item"
                  :disabled="isLastItem || isReordering"
                  class="ui-btn--toolbar inline-flex items-center gap-2"
                  :title="t('components.definitionCard.moveDownTitle')"
                  @click.stop="$emit('move-down')"
                >
                  <ArrowDown class="h-4 w-4 shrink-0" />
                  <span class="sr-only">{{ t('components.definitionCard.moveDownTitle') }}</span>
                </Button>
                <Button
                  variant="group-item"
                  class="ui-btn--toolbar inline-flex items-center gap-2 hover:text-red-600"
                  :title="t('components.definitionCard.removeItemTitle')"
                  @click.stop="$emit('remove')"
                >
                  <Trash2 class="h-4 w-4 shrink-0" />
                  <span class="sr-only">{{ t('components.definitionCard.removeItemTitle') }}</span>
                </Button>
              </div>

              <div
                v-if="showExternalDeleteButton && isOwner"
                class="flex flex-wrap justify-end ml-auto"
                role="group"
              >
                <Button
                  variant="toolbar"
                  class="inline-flex items-center gap-2 hover:text-red-600"
                  :title="t('components.definitionCard.removeFromLevelTitle')"
                  @click.stop="$emit('delete-item')"
                >
                  <MinusCircle class="h-4 w-4 shrink-0" />
                  <span>{{ t('components.definitionCard.removeFromLevelButton') }}</span>
                </Button>
              </div>
            </div>
            <!-- Audio, word type, lowest-score, selma'o, rafsi — second row under title -->
            <div v-if="showWordMetaRow" class="flex w-full flex-wrap items-center gap-2">
              <AudioPlayer
                v-if="(definition.sound_url || itemSoundUrl) && props.showAudio"
                :url="String(definition.sound_url || itemSoundUrl || '')"
                :collection-id="useApiForSound ? (props.collectionId ?? undefined) : undefined"
                :item-id="useApiForSound ? (props.itemId ?? undefined) : undefined"
                class="shrink-0"
              />
              <span
                v-if="isLojban && definition.type_name && props.showWordType"
                class="px-2 py-1 text-xs font-medium rounded-full"
                :class="getTypeClass(definition.type_name)"
              >
                {{ tm('wordTypes')[definition.type_name] }}
              </span>
              <span
                v-if="definition.canonical_word"
                class="px-2 py-1 text-xs font-medium bg-slate-50 text-slate-800 rounded-full inline-flex items-center gap-1 min-w-0 max-w-full"
              >
                <span class="text-slate-600 shrink-0">{{
                  t('components.definitionCard.canonicalFormLabel')
                }}</span>
                <span
                  v-if="isCanonicalTruncated"
                  class="text-nav-link hover:underline cursor-pointer min-w-0 truncate"
                  :title="t('components.definitionCard.clickToSeeFullWord')"
                  @click="showCanonicalModal = true"
                >
                  {{ displayedCanonical }}
                </span>
                <RouterLink v-else :to="canonicalWordLink" class="text-nav-link hover:underline">
                  {{ definition.canonical_word }}
                </RouterLink>
              </span>
              <RouterLink
                v-if="isLojban && !isPhrase && definition.selmaho"
                :to="{ path: '/', query: selmahoLinkQuery }"
                class="badge-definition-tag"
                :title="
                  definition.selmaho.length > MAX_VALSI_DISPLAY_LENGTH
                    ? definition.selmaho
                    : undefined
                "
                @click.stop
              >
                {{ t('components.definitionCard.selmaoLabel') }} {{ displayedSelmaho }}
              </RouterLink>
              <span
                v-if="!isPhrase && definition.official_rafsi"
                class="px-2 py-1 text-xs font-medium bg-gray-100 text-gray-700 rounded-full"
              >
                {{ definition.official_rafsi }}
              </span>
              <span
                v-if="!isPhrase && definition.experimental_rafsi"
                class="px-2 py-1 text-xs font-medium bg-amber-50 text-amber-800 rounded-full"
              >
                {{ t('components.definitionCard.experimentalRafsiLabel') }}
                {{ definition.experimental_rafsi }}
              </span>
            </div>
            <!-- Metadata Row -->
            <div class="flex flex-wrap items-center gap-2 mt-1 text-sm text-gray-500">
              <span
                v-if="definition.definitionid && definition.langid"
                class="italic text-gray-600"
              >
                {{ getLanguageName(definition.langid ?? definition.lang_id) }}
              </span>
              <span v-if="definition.definitionid && definition.username">·</span>
              <span v-if="definition.username">
                {{ t('components.definitionCard.by') }}
                <AuthorLink :username="definition.username" :author-url="definition.author_url" />
              </span>
              <span v-if="definition.created_at && definition.username">·</span>
              <span v-if="definition.created_at">
                {{ formatDateTime(definition.created_at) }}
              </span>
            </div>
          </div>
        </div>
      </div>
      <!-- Images and Content Layout -->
      <div class="mt-4 space-y-4">
        <!-- Front Image -->
        <div v-if="definition.has_front_image" class="flex justify-center">
          <img
            :src="`/api/collections/${collectionId}/items/${itemId}/image/front`"
            alt="Front side image"
            class="max-h-48 w-full rounded-lg object-contain bg-gray-50 hover:bg-gray-100 transition-colors"
          />
        </div>
      </div>
      <!-- Definition Content -->
      <div v-if="(hasNotes || showNotesEdit) && definition.definitionid" class="mt-3 pt-2 border-t">
        <div v-if="hasNotes">
          <div class="text-sm text-gray-600 bg-gray-50 rounded">
            <DefinitionContent v-if="notes" :source-tag="sourceTag" :content="notes" />
          </div>
        </div>
      </div>
      <!-- Back Image -->
      <div v-if="definition.has_back_image" class="flex justify-center">
        <img
          :src="`/api/collections/${collectionId}/items/${definition.item_id}/image/back`"
          alt="Back side image"
          class="max-h-48 w-full rounded-lg object-contain bg-gray-50 hover:bg-gray-100 transition-colors"
        />
      </div>

      <div
        v-if="showExpandedFrontContent"
        class="mt-2 text-sm font-semibold text-gray-800 whitespace-pre-wrap break-words"
      >
        {{ displayedFreeContent }}
      </div>

      <div class="text-sm text-gray-700 mt-2">
        <DefinitionContent
          :eager="eagerContent"
          :source-tag="sourceTag"
          :source-lang-id="definition.source_langid"
          :content="
            definition.definition || definition.free_content_back || definition.content || ''
          "
        />
      </div>
      <!-- Additional Info -->
      <div v-if="hasAdditionalInfo" class="mt-2 flex flex-col gap-2">
        <div
          v-if="definition.notes"
          class="w-full text-sm text-gray-600 bg-gray-100 p-2 rounded-md"
        >
          <h4 class="italic text-gray-600">{{ t('components.definitionCard.notesLabel') }}</h4>
          <DefinitionContent
            :eager="eagerContent"
            :source-tag="sourceTag"
            :source-lang-id="definition.source_langid"
            :content="definition.notes"
          />
        </div>
        <!-- Gloss Keywords (glosswords) -->
        <div
          v-if="definition.gloss_keywords && definition.gloss_keywords.length > 0"
          class="mt-3 pt-2 border-t"
        >
          <div class="flex flex-wrap gap-1">
            <span
              v-for="keyword in definition.gloss_keywords"
              :key="keyword.word"
              class="px-2 py-1 text-xs bg-blue-50 text-blue-700 rounded"
            >
              {{ keyword.word }}
            </span>
          </div>
        </div>

        <div v-if="definition.has_image" class="mt-4 flex justify-center">
          <img
            :src="`/api/jbovlaste/definition_image/${definition.definitionid}/image`"
            alt="Definition image"
            class="max-h-64 rounded-lg object-contain bg-gray-100"
          />
        </div>

        <div
          v-if="definition.etymology"
          class="w-full text-sm text-gray-600 bg-gray-100 p-2 rounded-md"
        >
          <h4 class="italic text-gray-600">
            {{ t('components.definitionCard.etymologyLabel') }}
          </h4>
          <DefinitionContent :source-tag="sourceTag" :content="definition.etymology" />
        </div>

        <div v-if="hasMetadata" class="w-full mt-2">
          <h4 class="italic text-gray-600 mb-2">
            {{ t('components.definitionCard.metadataLabel') }}
          </h4>

          <div class="overflow-x-auto border rounded-md">
            <table class="min-w-full divide-y divide-gray-200 text-sm">
              <thead class="bg-gray-50 text-xs font-semibold text-gray-500">
                <tr>
                  <th scope="col" class="px-3 py-2 text-left">
                    {{ t('components.definitionCard.metadataKey') }}
                  </th>

                  <th scope="col" class="px-3 py-2 text-left">
                    {{ t('components.definitionCard.metadataValue') }}
                  </th>
                </tr>
              </thead>

              <tbody class="bg-white divide-y divide-gray-100">
                <tr
                  v-for="(value, key) in definition.metadata"
                  :key="key"
                  class="hover:bg-gray-50/50"
                >
                  <td
                    class="px-3 py-2 whitespace-nowrap text-gray-500 font-mono text-xs font-semibold"
                  >
                    {{ key }}
                  </td>

                  <td class="px-3 py-2 text-gray-700">{{ value }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <div v-if="definition.examples && definition.examples.length > 0" class="w-full mt-2">
          <h4 class="italic text-gray-600 mb-2">
            {{ t('components.definitionCard.examplesLabel') }}
          </h4>

          <div class="overflow-x-auto border rounded-md">
            <table class="min-w-full divide-y divide-gray-200 text-sm">
              <thead class="bg-gray-50 text-xs font-semibold text-gray-500">
                <tr>
                  <th scope="col" class="px-3 py-2 text-left">#</th>

                  <th scope="col" class="px-3 py-2 text-left">Content</th>

                  <th scope="col" class="px-3 py-2 text-left">By</th>
                </tr>
              </thead>

              <tbody class="bg-white divide-y divide-gray-100">
                <tr
                  v-for="ex in definition.examples"
                  :key="ex.exampleid"
                  class="hover:bg-gray-50/50"
                >
                  <td class="px-3 py-2 whitespace-nowrap text-gray-400 font-mono text-xs">
                    {{ ex.examplenum }}
                  </td>

                  <td class="px-3 py-2 text-gray-700">
                    <DefinitionContent :source-tag="sourceTag" :content="ex.content ?? ''" />
                  </td>

                  <td class="px-3 py-2 whitespace-nowrap text-gray-500 text-xs">
                    {{ ex.username }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <div
          v-if="definition.owner_only && !props.disableOwnerOnlyLock"
          class="flex items-center gap-2 text-amber-600"
        >
          <Lock class="h-5 w-5 shrink-0" />
          <span class="text-sm">{{ t('components.definitionCard.ownerOnlyNote') }}</span>
        </div>
      </div>
      <!-- Canonical Form (only when different from main form) -->
      <div v-if="showCanonicalForm" class="mt-3 pt-3 border-t flex flex-col gap-1.5">
        <div class="flex items-center gap-2 text-xs font-semibold text-gray-400">
          <EqualApproximately class="h-3.5 w-3.5 text-blue-400" />
          <span>{{ t('components.definitionCard.canonicalLabel') }}</span>
        </div>

        <div class="code-snippet-surface">
          {{ flashcard?.canonical_form ?? definition.canonical_form }}
        </div>
      </div>
      <!-- Control Section -->
      <div v-if="!disableToolbar" class="mt-3">
        <div class="btn-group" role="group">
          <!-- Edit button -->
          <Button
            v-if="auth.state.isLoggedIn && definition.can_edit"
            variant="edit"
            class="ui-btn--group-item inline-flex items-center justify-center gap-2"
            @click="router.push(`/definition/${definition.definitionid}/edit`)"
          >
            <Pencil class="h-4 w-4 shrink-0" /> {{ t('components.definitionCard.editButton') }}
          </Button>
          <!-- Delete button -->
          <Button
            v-if="auth.state.isLoggedIn && auth.state.username === definition.username"
            variant="delete"
            class="ui-btn--group-item inline-flex items-center justify-center gap-2"
            @click="handleDeleteClick"
          >
            <Trash2 class="h-4 w-4 shrink-0" /> {{ t('components.definitionCard.deleteButton') }}
          </Button>
          <!-- Version History -->
          <RouterLink
            v-if="auth.state.isLoggedIn && !props.hideHistory"
            :to="`/definition/${definition.definitionid}/history?valsi_id=${definition.valsiid}`"
            class="ui-btn--history ui-btn--group-item inline-flex items-center justify-center gap-2"
          >
            <Clock class="h-4 w-4 shrink-0" /> {{ t('components.definitionCard.historyButton') }}
          </RouterLink>
          <!-- Comment -->
          <RouterLink
            v-if="auth.state.isLoggedIn && props.showCommentButton"
            :to="definitionDiscussionLink"
            class="ui-btn--create ui-btn--group-item inline-flex items-center justify-center gap-2"
          >
            <MessageSquarePlus class="h-4 w-4 shrink-0" />
            {{ t('components.definitionCard.commentButton') }}
          </RouterLink>
          <!-- Translate -->
          <Button
            v-if="auth.state.isLoggedIn"
            variant="create"
            class="ui-btn--group-item inline-flex items-center justify-center gap-2"
            :title="
              canLink
                ? t('components.definitionCard.translateButtonTitlePhrase')
                : t('components.definitionCard.translateButtonTitle')
            "
            @click="
              router.push({
                path: localePath('/valsi/add'),
                query: {
                  word: definition.valsiword ?? definition.word,
                  source_langid: definition.source_langid,
                  translate_from_def: canLink ? definition.definitionid : undefined,
                },
              })
            "
          >
            <Languages class="h-4 w-4 shrink-0" />
            {{ t('components.definitionCard.translateButton') }}
          </Button>
          <!-- Link existing -->
          <Button
            v-if="auth.state.isLoggedIn && canLink"
            variant="link"
            class="ui-btn--group-item inline-flex items-center justify-center gap-2"
            :title="t('components.definitionCard.linkExistingTitle')"
            @click="showLinkModal = true"
          >
            <LinkIcon class="h-4 w-4 shrink-0" /> {{ t('components.definitionCard.linkExisting') }}
          </Button>
          <!-- Discussions -->
          <RouterLink
            v-if="disableDiscussionButton && !disableDiscussionToolbarButton"
            :to="definitionDiscussionLink"
            class="ui-btn--read ui-btn--group-item inline-flex items-center justify-center gap-2"
          >
            <MessagesSquare class="h-4 w-4 shrink-0" />
            <span
              v-if="definition.comment_count && definition.comment_count > 0"
              class="inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full bg-black/10 px-1 text-xs font-semibold leading-none tabular-nums ring-1 ring-inset ring-black/15"
            >
              {{ definition.comment_count }}
            </span>
            {{ t('components.definitionCard.discussDefinitionButton') }}
          </RouterLink>
        </div>
      </div>
    </div>
    <div v-if="$slots.footer" class="definition-card-footer-slot">
      <slot name="footer" />
    </div>
    <button
      v-if="expandOnClick && collectionFooterLabel && !hideSourceCollection"
      type="button"
      class="definition-card-collection-footer text-left"
      @click.stop="onCardActivate($event, true)"
    >
      {{ t('components.definitionCard.collectionLinkLabel') }}
      <span class="definition-card-collection-footer-name">{{ collectionFooterLabel }}</span>
    </button>
    <RouterLink
      v-else-if="sourceCollectionLink && !hideSourceCollection"
      :to="sourceCollectionLink"
      class="definition-card-collection-footer"
      @click.stop
    >
      {{ t('components.definitionCard.collectionLinkLabel') }}
      <span class="definition-card-collection-footer-name">{{
        definition.collection_name || t('components.definitionCard.viewCollection')
      }}</span>
    </RouterLink>
  </div>
  <ModalComponent
    :show="showValsiModal"
    :title="t('components.definitionCard.fullWordModalTitle')"
    @close="showValsiModal = false"
  >
    <p class="text-sm text-gray-600 mb-3">{{ t('components.definitionCard.fullWordModalHint') }}</p>
    <RouterLink
      :to="valsiDefinitionLink"
      class="text-blue-700 hover:text-blue-800 hover:underline break-words font-medium"
      @click="showValsiModal = false"
    >
      {{ definition.valsiword ?? definition.word }}
    </RouterLink>
  </ModalComponent>
  <ModalComponent
    :show="showCollectionItemTitleModal"
    :title="t('components.definitionCard.fullWordModalTitle')"
    @close="showCollectionItemTitleModal = false"
  >
    <p class="mb-3 break-words font-medium text-gray-800">{{ collectionItemTitle }}</p>
    <RouterLink
      v-if="collectionItemTitleLink"
      :to="collectionItemTitleLink"
      class="text-blue-700 hover:text-blue-800 hover:underline"
      @click="showCollectionItemTitleModal = false"
    >
      {{ t('components.definitionCard.viewCollection') }}
    </RouterLink>
  </ModalComponent>
  <ModalComponent
    :show="showCanonicalModal"
    :title="t('components.definitionCard.fullWordModalTitle')"
    @close="showCanonicalModal = false"
  >
    <p class="text-sm text-gray-600 mb-3">{{ t('components.definitionCard.fullWordModalHint') }}</p>
    <RouterLink
      :to="canonicalWordLink"
      class="text-blue-700 hover:text-blue-800 hover:underline break-words font-medium"
      @click="showCanonicalModal = false"
    >
      {{ definition.canonical_word }}
    </RouterLink>
  </ModalComponent>
  <!-- Link Existing Definition Modal -->
  <ModalComponent
    :show="showLinkModal"
    :title="t('components.definitionCard.modalTitle')"
    @close="showLinkModal = false"
  >
    <div class="space-y-4">
      <div class="relative">
        <Input
          v-model="linkSearchQuery"
          type="text"
          :placeholder="t('components.definitionCard.searchPlaceholder')"
          class="w-full px-4 py-2 border rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500 pr-10"
          @input="handleLinkSearch"
        />
        <div class="absolute right-3 top-2.5">
          <Loader2 v-if="isSearching" class="h-5 w-5 animate-spin text-blue-500" />
          <Search v-else class="h-5 w-5 text-gray-400" />
        </div>
      </div>

      <div class="max-h-96 overflow-y-auto space-y-2">
        <div
          v-if="linkSearchResults.length === 0 && !isSearching"
          class="text-center py-4 text-gray-500"
        >
          {{ t('components.definitionCard.noResults') }}
        </div>

        <div
          v-for="res in linkSearchResults"
          :key="res.definitionid"
          class="p-3 border rounded-lg hover:border-blue-300 hover:bg-blue-50 cursor-pointer transition-colors group"
          @click="handleLinkTo(res)"
        >
          <div class="flex justify-between items-start">
            <div class="min-w-0 flex-1">
              <div class="font-bold text-blue-700 truncate group-hover:underline">
                {{ res.valsiword }}
              </div>

              <div class="text-sm text-gray-600 line-clamp-2">{{ res.definition }}</div>

              <div class="mt-1 flex items-center gap-2 text-xs text-gray-400">
                <span>{{
                  t('components.activityVotes.inLanguage', {
                    language: getLanguageName(res.langid),
                  })
                }}</span>
                <span v-if="res.source_langid === 1">
                  · {{ t('components.definitionCard.wordType') }} {{ res.type_name }}
                </span>
              </div>
            </div>
            <Button variant="success" class="ml-2 py-1 px-3 text-sm">
              {{ t('components.definitionCard.link') }}
            </Button>
          </div>
        </div>
      </div>
    </div>
  </ModalComponent>
  <DeleteConfirmation
    :show="showDeleteConfirm"
    :title="t('components.definitionCard.deleteConfirmTitle')"
    :message="
      t('components.definitionCard.deleteConfirmMessage', {
        word: definition.valsiword ?? definition.word,
      })
    "
    :is-deleting="isDeleting"
    @confirm="confirmDelete"
    @cancel="cancelDelete"
  />
</template>

<script setup lang="ts">
import { Button, Input } from '@packages/ui'
import {
  ArrowUp,
  ArrowDown,
  Trash2,
  Pencil,
  Lock,
  MessagesSquare,
  MessageSquare,
  Clock,
  MessageSquarePlus,
  MinusCircle,
  GalleryHorizontalIcon,
  EqualApproximately,
  Languages,
  Link as LinkIcon,
  Search,
  Loader2,
} from '@lucide/vue'
import { computed, ref, watch, type PropType } from 'vue'
import { RouterLink, useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useLocalePath } from '@/composables/useLocalePath'
import { entryPath } from '@/utils/entryPath'
import { getTypeClass } from '@/utils/wordTypeUtils' // Import shared utility

/** Shape used by this card; API definitions may include more fields. */
interface DefinitionRecord {
  definitionid?: number
  valsiword?: string
  word?: string
  langid?: number
  lang_id?: number
  valsiid?: number
  type_name?: string
  definition?: string
  score?: number
  user_vote?: number
  notes?: string
  decomposition?: string[]
  canonical_word?: string
  official_rafsi?: string
  experimental_rafsi?: string
  rafsi?: string
  selmaho?: string
  comment_count?: number
  similarity?: number
  has_front_image?: boolean
  has_back_image?: boolean
  item_id?: number
  content?: string
  free_content_front?: string
  free_content_back?: string
  gloss_keywords?: Array<{ word: string }>
  has_image?: boolean
  metadata?: Record<string, unknown>
  examples?: Array<{
    exampleid?: number
    examplenum?: number
    content?: string
    username?: string
  }>
  owner_only?: boolean
  canonical_form?: string
  can_edit?: boolean
  username?: string
  author_url?: string | null
  created_at?: string
  etymology?: string
  has_sound?: boolean
  langrealname?: string
  sound_url?: string
  collection_id?: number
  collection_name?: string
  source_langid?: number
  match_count?: number
}

interface LinkSearchDefinition {
  source_langid?: number
  definitionid: number
  valsiword?: string
  definition?: string
  langid?: number
  type_name?: string
}

interface LanguageOption {
  id: number
  tag?: string
  real_name: string
  english_name?: string
  lojban_name?: string
}

import { deleteDefinition, searchDefinitions, linkDefinitions } from '@/api'
import ClipboardButton from '@/components/ClipboardButton.vue'
import AuthorLink from '@/components/AuthorLink.vue'
import CollectionWidget from '@/components/CollectionWidget.vue'
import DeleteConfirmation from '@/components/DeleteConfirmation.vue'
import ModalComponent from '@/components/ModalComponent.vue'
import VoteButtons from '@/components/VoteButtons.vue'
import { useAuth } from '@/composables/useAuth'
import { type CachedCollection } from '@/composables/useCollectionsCache'
import { useDateFormat } from '@/composables/useDateFormat'
import { useError } from '@/composables/useError'
import { isSemanticPreciseMatch } from '@/utils/searchQueryUtils'
import AudioPlayer from './AudioPlayer.vue'
import DefinitionContent from './DefinitionContent.vue'
const { t, tm, locale } = useI18n()
const auth = useAuth()
const route = useRoute()
const router = useRouter()
const { showError } = useError()
const { formatDateTime } = useDateFormat()

const props = defineProps({
  collections: {
    type: Array as PropType<CachedCollection[]>,
    default: () => [],
  },
  eagerContent: Boolean,
  showDefinitionNumber: {
    type: Boolean,
  },
  definitionId: {
    type: Number,
    default: null,
  },
  showAudio: {
    type: Boolean,
    default: true,
  },
  showWordType: {
    type: Boolean,
    default: true,
  },
  showVoteButtons: {
    type: Boolean,
    default: true,
  },
  disableDiscussionButton: {
    type: Boolean,
    default: false,
  },
  disableOwnerOnlyLock: {
    type: Boolean,
    default: false,
  },
  disableDiscussionToolbarButton: {
    type: Boolean,
    default: false,
  },
  disableToolbar: {
    type: Boolean,
    default: false,
  },
  hideFindSimilar: {
    type: Boolean,
    default: false,
  },
  disableBorder: {
    type: Boolean,
    default: false,
  },
  definition: {
    type: Object as PropType<DefinitionRecord>,
    required: true,
  },
  languages: {
    type: Array as PropType<LanguageOption[]>,
    required: true,
  },
  notes: {
    type: String,
    default: null,
  },
  showCommentButton: {
    type: Boolean,
    default: false,
  },
  hideHistory: {
    type: Boolean,
    default: false,
  },
  collectionId: { type: Number, default: undefined },
  itemId: { type: Number, default: undefined },
  /** Single-collection context: the "from collection" footer link is redundant. */
  hideSourceCollection: { type: Boolean, default: false },
  showScore: {
    type: Boolean,
    default: false,
  },
  /** When set with showScore, suppress similarity badge for valsi/gloss exact matches (semantic search). */
  semanticSearch: {
    type: Boolean,
    default: false,
  },
  searchQuery: {
    type: String,
    default: '',
  },
  showEditButton: {
    type: Boolean,
    default: false,
  },
  showReorderControls: {
    type: Boolean,
    default: false,
  },
  showNotesEdit: {
    type: Boolean,
    default: false,
  },
  flashcard: {
    type: Object as PropType<{ canonical_form?: string } | null>,
    default: null,
  },
  isOwner: {
    type: Boolean,
    default: false,
  },
  isReordering: {
    type: Boolean,
    default: false,
  },
  isFirstItem: {
    type: Boolean,
    default: false,
  },
  isLastItem: {
    type: Boolean,
    default: false,
  },
  /** When true, clicking the card expands all matching collection items. */
  expandOnClick: {
    type: Boolean,
    default: false,
  },
  showExternalDeleteButton: {
    type: Boolean,
    default: false,
  },
  isLoading: {
    type: Boolean,
    default: false,
  },
})

const emit = defineEmits([
  'move-up',
  'move-down',
  'remove',
  'collection-updated',
  'delete',
  'refresh-definitions',
  'edit-item',
  'delete-item',
  'card-activate',
])

const MAX_VALSI_DISPLAY_LENGTH = 30

const collections = ref<CachedCollection[]>(props.collections)
const showDeleteConfirm = ref(false)
const showValsiModal = ref(false)
const showCanonicalModal = ref(false)
const showCollectionItemTitleModal = ref(false)
const isDeleting = ref(false)

const showSimilarityBadge = computed(() => {
  if (props.isLoading || !props.showScore || props.definition.similarity == null) return false
  if (
    props.semanticSearch &&
    props.searchQuery &&
    isSemanticPreciseMatch(props.definition, props.searchQuery)
  ) {
    return false
  }
  return true
})

const valsiWord = computed(() => props.definition.valsiword ?? props.definition.word ?? '')
const unboundTitle = computed(() => {
  if (props.definition.definitionid) return ''
  return (
    props.definition.valsiword ||
    props.definition.word ||
    props.definition.free_content_front ||
    ''
  ).trim()
})
const sourceCollectionLink = computed(() => {
  const id = props.definition.collection_id ?? props.collectionId
  if (!id) return null
  if (props.definition.collection_name) return `/collections/${id}`
  if (!props.definition.definitionid) return `/collections/${id}`
  return null
})
const collectionItemId = computed(() => props.definition.item_id ?? props.itemId ?? null)
const isCollectionItemCard = computed(
  () =>
    collectionItemId.value != null &&
    (props.definition.collection_id != null || props.collectionId != null)
)
/**
 * Collection-item cards in dictionary search results carry the collection name
 * (see mapCollectionItemToDefinition); cards inside a collection page do not.
 */
const isSearchCollectionItem = computed(
  () => isCollectionItemCard.value && !!props.definition.collection_name
)
const collectionItemTitle = computed(() =>
  (
    props.definition.valsiword ||
    props.definition.word ||
    props.definition.free_content_front ||
    ''
  ).trim()
)
/**
 * Link to the collection page, targeting this item: the collection opens on the page
 * holding it, scrolls to it and highlights it (see CollectionDetail `?item=`).
 */
const collectionItemTitleLink = computed(() => {
  const id = props.definition.collection_id ?? props.collectionId
  if (!id) return null
  const itemId = collectionItemId.value
  return itemId != null
    ? { path: '/collections/' + id, query: { item: String(itemId) } }
    : '/collections/' + id
})
const collectionItemTitleRef = ref<HTMLElement | null>(null)
const onCollectionItemTitleClick = (event: MouseEvent) => {
  // Let modified clicks (new tab/window) behave like a normal link.
  if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return
  const heading = collectionItemTitleRef.value
  const link = event.currentTarget as HTMLElement | null
  const overflows = (el: HTMLElement | null) =>
    !!el && (el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1)
  if (overflows(heading) || overflows(link)) {
    event.preventDefault()
    showCollectionItemTitleModal.value = true
  }
}
const collectionDefinitionText = computed(
  () => props.definition.definition || props.definition.free_content_back || ''
)
const showCollectionWidget = computed(
  () => auth.state.isLoggedIn && !!(props.definition.definitionid || isCollectionItemCard.value)
)
const collectionFooterLabel = computed(
  () =>
    props.definition.collection_name ||
    (sourceCollectionLink.value ? t('components.definitionCard.viewCollection') : '')
)
const onCardActivate = (event?: MouseEvent, fromFooter = false) => {
  if (!props.expandOnClick) return
  if (!fromFooter) {
    const target = event?.target as HTMLElement | undefined
    if (target?.closest('a, button, input, textarea, select')) return
  }
  emit('card-activate')
}
const displayedValsi = computed(() =>
  valsiWord.value.length > MAX_VALSI_DISPLAY_LENGTH
    ? valsiWord.value.slice(0, MAX_VALSI_DISPLAY_LENGTH) + '…'
    : valsiWord.value
)
const isValsiTruncated = computed(() => valsiWord.value.length > MAX_VALSI_DISPLAY_LENGTH)
const canonicalWord = computed(() => props.definition.canonical_word ?? '')
const displayedCanonical = computed(() =>
  canonicalWord.value.length > MAX_VALSI_DISPLAY_LENGTH
    ? canonicalWord.value.slice(0, MAX_VALSI_DISPLAY_LENGTH) + '…'
    : canonicalWord.value
)
const isCanonicalTruncated = computed(() => canonicalWord.value.length > MAX_VALSI_DISPLAY_LENGTH)
const canonicalWordLink = computed(() => ({
  path: `/valsi/${encodeURIComponent(canonicalWord.value.replace(/ /g, '_'))}`,
}))
const definitionDiscussionLink = computed(() => {
  const definitionId = props.definition.definitionid
  const valsiId = props.definition.valsiid
  if (!definitionId || !valsiId) return '/comments'
  return `/comments?valsi_id=${valsiId}&definition_id=${definitionId}`
})

const localePath = useLocalePath()
const sourceTag = computed(
  () => props.languages.find((l) => l.id === props.definition.source_langid)?.tag
)
const isLojban = computed(() => (props.definition.source_langid ?? 1) === 1)
const valsiDefinitionLink = computed(() => {
  if (!props.definition.definitionid) return '#'

  const isWiki = props.definition.type_name === 'wiki'
  const word = valsiWord.value.replace(/ /g, '_')
  if (isWiki) {
    return { path: `/wiki/${encodeURIComponent(word)}` }
  }

  const query: { highlight_definition_id: number; langid?: number } = {
    highlight_definition_id: props.definition.definitionid,
  }
  const langId = props.definition.langid ?? props.definition.lang_id
  if (langId != null) {
    query.langid = langId
  }

  return {
    path: localePath(entryPath(valsiWord.value, sourceTag.value)),
    query,
  }
})
const displayedFreeContent = computed(() => {
  const raw = props.definition.free_content_front || props.definition.word || ''
  return raw
})
const showExpandedFrontContent = computed(() => {
  if (props.definition.definitionid) return false
  if (unboundTitle.value) return false
  return displayedFreeContent.value.trim().length > 0
})
const displayedSelmaho = computed(() => {
  const s = props.definition.selmaho || ''
  return s.length > MAX_VALSI_DISPLAY_LENGTH ? s.slice(0, MAX_VALSI_DISPLAY_LENGTH) + '…' : s
})

const canLink = computed(() => props.definition.type_name === 'phrase')

const showCanonicalForm = computed(() => {
  const canonical = props.flashcard?.canonical_form || props.definition?.canonical_form
  if (!canonical) return false
  const main = (
    props.definition.valsiword ??
    props.definition.word ??
    props.definition.free_content_front ??
    ''
  )
    .trim()
    .toLowerCase()
  return main !== canonical.trim().toLowerCase()
})

const itemSoundUrl = computed(() => {
  if (!props.showAudio || !props.definition?.has_sound || !props.collectionId || !props.itemId)
    return null
  return `/api/collections/${props.collectionId}/items/${props.itemId}/sound`
})

const isPhrase = computed(() => {
  return props.definition.type_name === 'phrase'
})

/** Second row: audio, word type, lowest-score (canonical), selma'o, rafsi. */
const showWordMetaRow = computed(() => {
  const hasAudio = Boolean((props.definition.sound_url || itemSoundUrl.value) && props.showAudio)
  const hasType = Boolean(isLojban.value && props.definition.type_name && props.showWordType)
  const hasCanonical = Boolean(props.definition.canonical_word)
  const hasSelmaho = isLojban.value && !isPhrase.value && Boolean(props.definition.selmaho)
  const hasRafsi =
    !isPhrase.value &&
    Boolean(props.definition.official_rafsi || props.definition.experimental_rafsi)
  return hasAudio || hasType || hasCanonical || hasSelmaho || hasRafsi
})

/** True when sound should be loaded via api (getItemSoundBlob) so Bearer is sent; false for external URLs. */
const useApiForSound = computed(() => {
  const url = props.definition?.sound_url || itemSoundUrl.value
  return Boolean(
    url && !String(url).startsWith('http') && props.collectionId != null && props.itemId != null
  )
})

// Linking Modal State
const showLinkModal = ref(false)
const linkSearchQuery = ref('')
const linkSearchResults = ref<LinkSearchDefinition[]>([])
const isSearching = ref(false)
let searchTimeout: ReturnType<typeof setTimeout> | null = null

const handleLinkSearch = () => {
  if (searchTimeout) clearTimeout(searchTimeout)
  if (!linkSearchQuery.value.trim()) {
    linkSearchResults.value = []
    return
  }

  searchTimeout = setTimeout(async () => {
    isSearching.value = true
    try {
      const res = await searchDefinitions({
        query: linkSearchQuery.value,
        word_type: 'phrase',
        per_page: 20,
      })
      // Filter out current definition
      linkSearchResults.value = res.data.definitions.filter(
        (d: LinkSearchDefinition) => d.definitionid !== props.definition.definitionid
      )
    } catch (e) {
      console.error('Search error', e)
    } finally {
      isSearching.value = false
    }
  }, 400)
}

const handleLinkTo = async (target: LinkSearchDefinition) => {
  if (!confirm(t('components.definitionCard.linkConfirm'))) return

  try {
    await linkDefinitions(props.definition.definitionid, target.definitionid)
    showLinkModal.value = false
    emit('refresh-definitions')
  } catch (e: unknown) {
    console.error('Linking error', e)
    let message = t('components.definitionCard.linkError')
    if (typeof e === 'object' && e !== null && 'response' in e) {
      const ex = e as { response?: { data?: { error?: string } } }
      const err = ex.response?.data?.error
      if (typeof err === 'string') message = err
    }
    showError(message)
  }
}

watch(
  () => props.collections,
  (newCollections) => {
    collections.value = newCollections
  },
  { immediate: true }
)

const updateCollections = (updatedCollections: CachedCollection[]) => {
  collections.value = updatedCollections
  emit('collection-updated', updatedCollections)
}

const hasNotes = computed(() =>
  Boolean(
    (props.notes || '').trim() !== '' ||
    props.definition.has_front_image ||
    props.definition.has_back_image
  )
)

const hasMetadata = computed(() => {
  return props.definition.metadata && Object.keys(props.definition.metadata).length > 0
})

const hasAdditionalInfo = computed(() => {
  return (
    props.definition.notes ||
    props.definition.selmaho ||
    props.definition.etymology ||
    (props.definition.examples && props.definition.examples.length > 0) ||
    props.definition.has_image ||
    props.definition.owner_only ||
    hasMetadata.value
  )
})

const selmahoLinkQuery = computed(() => {
  return {
    mode: 'dictionary',
    selmaho: props.definition.selmaho,
    q: '',
  }
})

// Remove the local getTypeClass implementation

const getLanguageName = (langId: number | undefined) => {
  const lang = props.languages.find((l) => l.id === langId)
  if (!lang) return ''
  if (locale.value === 'jbo') {
    return lang.lojban_name || lang.real_name
  }
  return lang.real_name
}

const handleDeleteClick = () => {
  showDeleteConfirm.value = true
}

const LOJBAN_LANGID = 1

/** True when this card is a Lojban-language definition (no stored embeddings). */
const isLojbanDefinitionLanguage = computed(() => {
  const langId = Number(props.definition.langid ?? props.definition.lang_id)
  if (Number.isFinite(langId) && langId === LOJBAN_LANGID) return true
  const lang = props.languages.find((l) => l.id === langId || Number(l.id) === langId)
  if ((lang?.tag || '').toLowerCase() === 'jbo') return true
  const names = [
    props.definition.langrealname,
    lang?.real_name,
    lang?.english_name,
    lang?.lojban_name,
  ]
    .filter(Boolean)
    .map((s) => String(s).toLowerCase().replace(/\./g, ''))
  return names.some((n) => n === 'lojban' || n === 'jbo')
})

const canFindSimilar = computed(() => {
  if (props.hideFindSimilar) return false
  if (!props.definition.definitionid) return false
  return !isLojbanDefinitionLanguage.value
})

const findSimilar = () => {
  if (!canFindSimilar.value) return
  const definitionId = props.definition.definitionid
  if (!definitionId) return
  const currentLocale = (locale.value as string) || 'en'
  router.push({
    path: `/${currentLocale}`,
    query: {
      ...route.query,
      q: undefined,
      page: undefined,
      mode: 'dictionary',
      definition_id: String(definitionId),
    },
  })
}

const confirmDelete = async () => {
  if (!props.definition.definitionid) return
  isDeleting.value = true
  try {
    const valsiWord = props.definition.valsiword ?? props.definition.word
    const response = await deleteDefinition(props.definition.definitionid)
    emit('refresh-definitions') // Notify parent to refresh the list
    showDeleteConfirm.value = false

    // Check if valsi was deleted or if there are no remaining definitions
    const responseData = response.data
    if (responseData.valsi_deleted || !responseData.has_remaining_definitions) {
      // Redirect to home page if valsi was deleted or no definitions remain
      router.push('/')
    } else {
      // Redirect to valsi page if definitions still exist
      router.push(`/valsi/${valsiWord}`)
    }
  } catch (error) {
    console.error('Error deleting definition:', error)
    // Optionally show an error message to the user
  } finally {
    isDeleting.value = false
  }
}

const cancelDelete = () => {
  showDeleteConfirm.value = false
}
</script>

<style scoped>
.definition-card-footer-slot {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem;
  min-width: 0;
  padding: 0.5rem 1rem;
  border-top: 1px solid #e5e7eb;
}
</style>
