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

## Dictionary keyboard shortcut

The local browser preference `lensisku.searchShortcut` contains JSON with `version` 1, a `mode`
(`off`, `s`, `/`, `primary` or `custom`) and a lowercase ASCII `letter` for the custom shortcut.
Missing, invalid or unsupported versions leave shortcuts disabled. OpenSearch 1.1 discovery
uses `/opensearch.xml`. The browser chooses the keyword and the settings menu also provides
a site search URL for the active interface locale.

## Search categories

On `GET /waves/search`, the optional `category` selects `discussions`, `wiki` or `mail`.
Use `dictionary` to request only the other sources’ counts. The response adds `source_counts`
for nonempty categories and `best_source` for the strongest match when available.
`semantic=false` selects lexical matches. With a category, `threads=true` groups matching mail
by nonblank subject before counting and paging. Optional timestamps use inclusive `from` and
exclusive `before` boundaries. Requests without a category retain the existing
response shape.

## Activity listing

`GET /waves/listing` returns JSON version 1 with `items`, `total`, `page`, and `per_page`.
A row is identified by `kind` and `id`. Only mail with `threads=true` groups by cleaned subject.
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
