# File formats

Every file or payload lensisku writes for people to keep, move or re-import carries a version. Reading it
runs the same steps: check the format name and version, accept older versions (missing fields take defaults),
refuse newer ones with a clear message, then turn the document into typed values.

| Format | Owner | Current version | Older files | Newer files |
|---|---|---|---|---|
| Full collection export, `format: "lensisku.collection"` | `src/collections/dto.rs` (`COLLECTION_EXPORT_FORMAT_VERSION`), `src/collections/service.rs` (`check_import_format`), `frontend/src/utils/collectionExport.ts` | 2 (`format_version`; missing means 1) | accepted; every version 2 field is optional | refused with 400: "Export format_version N is newer than supported" |
| Semantic graph, `semantic-graph.json` | `frontend/src/pages/SemanticGraphPage.vue` | 1 (`v`, missing means 1) | Keep Cytoscape model positions, zoom and pan. Recompute which labels fit. Files are limited to 8 MiB, 200 nodes and 6,400 elements. | Reject with a localized import error. |

## What a collection export contains

`collection`, `items` and `levels`. Each item carries its content (front and back, language, direction,
`auto_progress`, `script_code`, `is_original`, canonical-form settings, quiz answer, audio as a `sound_url`
data URL) and, for dialogues, a `dialogue` object. The dialogue script in `free_content_front` is the single
source of truth for the lines, per-line glosses and every question (`? fill:`, `? bank:`, `? choice:`). The
parsed `dialogue.structure` in the file is informational and ignored on import.

Full JSON backups keep the course order because levels reference item positions.
PDF, LaTeX, XML and TSV collection downloads sort by case-insensitive headword.
Custom cards use their front text. Equal headwords retain their collection order.

It never contains user progress: no scores, due dates, review history or per-question ratings.

## Frontend asset retention metadata

`building/publish-frontend.mjs` writes `frontend/dist.asset-retention.json` outside the served
directory. Its format is `lensisku.frontend-assets`, version `1`. `currentAssets` lists paths
relative to dist; `lastReferencedAt` maps asset paths to Unix timestamps in milliseconds.
Each successful publication refreshes timestamps for both the previous and new current assets,
then removes non-current assets whose timestamps are more than 90 days old. Missing metadata
starts a full grace period for existing assets. Invalid or unsupported metadata stops publication
before served files change. Metadata is replaced atomically before any asset deletion.

## Changing a format

1. Bump the version constant on both sides (backend and frontend).
2. Make new fields optional so older files still load, and say what the default is.
3. Add a test that imports a literal sample of the previous version and keep it forever.
   (Open: there is no literal version 1 sample test yet; the round-trip tests in
   `src/collections/import_tests.rs` cover version 2.)
4. Update this page in the same commit.

## Browser search

The HTML search link advertises the OpenSearch 1.1 description at `/opensearch.xml`.
The browser substitutes `{searchTerms}` into the dictionary search URL.

## Search categories

On `GET /waves/search`, the optional `category` selects `discussions`, `wiki` or `mail`.
Use `dictionary` to request only the other sources’ counts. The response adds `source_counts`
for nonempty categories and `best_source` for the strongest match when available.
The `discussions` count includes mail. The `mail` count is a subset.
`semantic=false` selects lexical matches. With a category, `threads=true` groups matching
comments by thread ID and mail by nonblank cleaned subject before counting and paging.
The strongest matching message represents each thread. Its `relevance.match_count` gives
the number of visible matches in that thread. Optional timestamps use inclusive `from` and
exclusive `before` boundaries. Requests without a category retain the existing
response shape.

### Redis search entries

Search cache keys use `<namespace>:v2:<digest>`. The digest is SHA-256 of structured JSON,
encoded as unpadded URL-safe Base64. The dictionary namespaces `search`, `fast_search` and
`semantic_search` store the internal definition response for the request and resolved collection
IDs. The `recent_changes:wave_counts` namespace stores only `source_counts` and `best_source`.
The key includes viewer, trimmed term, semantic mode, source, collection, thread grouping
and date range. Pagination and sort do not change these counts. Older keys expire unused.

## Dictionary search preferences

The Home query snapshot in `lensisku:lastHomeQuery` stores the same string values as the URL.
Dictionary uses `mode=dictionary` and a separate `semantic=true` or `semantic=false` filter.
An explicit URL value takes precedence over the snapshot. By meaning defaults on when neither
supplies a value. Switching sources keeps the live search text and starts at page one.

## All events and My feed

The local storage key `lensisku:eventMode:v1` stores `events` or `news`. Missing, invalid
or inaccessible values default to `news` (My feed).

All events requests `GET /jbovlaste/changes?view=feed&types=comment,definition,valsi,message,wiki`.
Include `valsi` explicitly for new dictionary entries. The default feed still omits them.
Each event has a stable `event_id`. Pass the opaque `feed-v1:` cursor back as `after`.
My feed uses `types=news` without `view=feed` and keeps its own cursor format.

## Activity listing

`GET /waves/listing` returns JSON version 1 with `items`, `total`, `page`, and `per_page`.
Mixed listings also return `source_counts` with visible `discussions`, `wiki` and `mail` totals.
With `counts_only=true`, the listing returns the same totals and an empty `items` array.
A row is identified by `kind` and `id`.
With `threads=true`, comments group by thread ID and mail by nonblank cleaned subject.
The `discussions` source includes mail, which remains independently selectable with `source=mail`.
The newest matching message represents the group and `match_count` counts matching messages.
Messages without a subject stay separate. Dates use inclusive `from` and exclusive `before`
timestamps. The client rejects unknown versions. The `excerpt` string is a bounded display
preview (up to 2,048 source characters plus an ellipsis). Render it according to the source.
Mirrored wiki previews use article Markdown with local links. Mail prefers plain text and
falls back to the HTML body. Sanitize rendered markup before displaying it.

## Dictionary sitemap

The public XML uses the Sitemaps 0.9 namespace. Both `/sitemap.xml` and the existing
`/api/jbovlaste/sitemap.xml` return a sitemap index. Follow its `loc` elements to the
`/sitemap-N.xml` URL sets. The old endpoint previously returned a single URL set.
Consumers should read the index on each crawl because groups can appear or disappear.
