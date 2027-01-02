# lensisku backend: architecture principles and guidelines

These are the rules the lensisku backend follows, why, and where they are (or are not yet) applied.

## 1. Layering

- Each domain module has `controller.rs` → `service.rs` → `dto.rs` / `models.rs`.
  - **Controllers**: extract request data, authorize, call one service function, map the result
    to an `HttpResponse`. No SQL.
  - **Services**: business logic and SQL. Never build an `HttpResponse`.
  - **DTOs**: parse and validate at the HTTP edge, so services take typed values
    ("one owner per interpretation": normalise once, don't re-parse downstream).
- Reuse an already-open connection/transaction instead of taking a second one from the pool;
  nested pool checkouts under load exhaust the pool.
- Not enforced by tooling yet.

## 2. Error handling

- Never panic on untrusted input: `Result` + an error enum + `?`.
  `unwrap`/`expect`/`panic` are clippy warnings, allowed in tests only (`clippy.toml`).
- Use typed error enums and match on **variants**, never on `e.to_string()`.
  - `AppError` / `AppResult` (crate-wide).
  - `FlashcardError` (`src/flashcards/error.rs`): `LevelNotFound`, `NotFound`, `AccessDenied`,
    `BadRequest`, `Other(String)`, `Source(Box<dyn Error>)`. `Display` reproduces the legacy strings
    and `Source` delegates `Display` and `source()`, so response bodies stay byte-identical.
  - `ExportError` (`src/export/service.rs`): `InvalidLanguage`, `AccessDenied`, `BadRequest`,
    `NotFound`, `Other`.
- Status mapping: validation → 400, auth → 403, missing resource → 404, everything else → 500.
- Controllers keep their existing JSON/plain bodies (the frontend shows `response.data.error`);
  `AppError`'s own `ResponseError` body differs, so it is not used blindly in older controllers.
- Access logs record status, size and duration. Shared error handlers record incident IDs
  with status or error category, and panic hooks report source locations. Keep request URLs,
  panic payloads and raw upstream bodies out of those logs. Generic 5xx responses use no-store.
  The hosting proxy sets nosniff, same-origin framing and strict-origin-when-cross-origin referrers.
- Logging goes through the `log` crate; no `println!`/`eprintln!` outside tests.

- Signup returns only an access token. Keep it until expiry and clear any previous refresh token.
  Login and OAuth sessions can refresh early when the server issued a refresh token.

## 3. Performance

- Hosting frontend builds stage outside the served `frontend/dist`, publish assets before
  HTML using per-file atomic renames, and retain old files so open tabs keep loading their
  hashed chunks. Existing asset names cannot change contents. After successful publication,
  each deploy removes assets retired for over 90 days using versioned reference metadata,
  not file mtimes. Current assets are protected, legacy assets get a first-use grace period,
  and a lock serializes publishers. The served tree must not be removed during a normal build.

- **Never block the async runtime.** CPU-bound or blocking work goes to `spawn_blocking` /
  `tokio::fs`: bcrypt, SMTP sends (a blocking `lettre` send on the current-thread main runtime
  once stalled pooled connections "idle in transaction" and made requests take 25–106 s after boot;
  now 9–30 ms), PDF export file I/O. Subprocesses have timeouts and `kill_on_drop`.
- **Avoid round trips.** Replace per-row SQL in loops with one set-based statement
  (`UNNEST`, `= ANY($n)`) when behaviour can be kept identical. Done for: thread participants and
  block checks, role permissions, comment hashtags, version-restore keyword mappings, level
  prerequisites, add-cards-to-level, level data in `export_collection_full`.
- **Cache with explicit keys and invalidation.** `index.html` is cached in `utils/seo.rs` and
  reloaded when its mtime/size changes; locale catalogs are parsed once (`LazyLock`).
- Cache the two parts of all-source search independently. Redis stores grouped dictionary pages
  for 60 seconds under the existing definition invalidation prefixes. Include resolved popular
  collection IDs in the key and recheck all cached cards against current public membership in
  one query. A semantic hit skips embedding generation.
  Cache source counts and the strongest source for 30 seconds under recent changes, scoped
  to the viewer and visibility filters. Page changes reuse counts. Never cache discussion
  bodies or degraded semantic results here. Redis timeouts and errors fall back to live search.
- Public collection downloads accept one ID and one format. Filtered searches still require
  authentication. Each download checks public visibility and hashes PostgreSQL row versions
  for the collection, linked definitions, media and course structure. Edits invalidate all
  formats on the next read, even for direct SQL changes. Redis holds binary files up to
  32 MiB for one hour. Recheck the version after rendering before serving or caching.
- Dictionary and collection PDFs use the same picture layout for every language. Definition
  and item attachments fill the column, preserving aspect ratio. Only pictures that would
  exceed the printable page height shrink to fit. Long entries can break between pictures.
- The dictionary page requests every format with `background=true`. On a cache miss the authenticated
  endpoint returns 202 and Retry-After. The page repeats the same request until the file is
  available, generation fails, or 15 minutes elapse. Each process runs at most two interactive
  background exports, shared by source, target, format and score filter. A poll retries admission when
  both slots are busy. Only published files survive a restart. Collection exports and clients
  that omit the flag keep synchronous downloads.
- Public dictionary downloads serve the last successful export during refresh. Edits advance
  a revision. Background and on-demand generation replace the whole artifact after success,
  and a generation for an older revision cannot overwrite a newer artifact.
- **Cap input-derived sizes**: actix payload limits, `pagination.rs` caps, clamp every
  user-controlled limit. Image upload routes use `ImageJson` to allow for base64 expansion
  (8 MiB per JSON request, 30 MiB for collection items with two images and audio).
  Keep decoded file limits in the validators. WebP is accepted for definitions, collection
  items, covers and avatars.
- Justify performance changes with before/after measurements.
- Use typed binds that match column types (`$1::int`, `f64` for DOUBLE PRECISION); mismatches
  surface as runtime 500s.

## 4. Testing and quality gates

- Before every commit: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`.
  CI (`.github/workflows/rust.yml`) runs the same plus a `db-tests` job.
- `[lints]` in `Cargo.toml`: `unsafe_code = "deny"` (not `forbid`: `ndarray::s!` expands with an
  allow) and a clippy deny-list (`await_holding_lock`, `implicit_clone`, `clone_on_copy`, …).
- DB-backed tests are `#[ignore]` and guarded by `src/test_db_guard.rs`: loopback host only and
  the database name must contain `test`. Validate explicit host addresses as well as hostnames.
  The boundary tests take `SECURITY_TEST_DATABASE_URL` and `SECURITY_TEST_REDIS_URL`.
  Dictionary export tests seed a private test language in `EXPORT_TEST_DATABASE_URL`.
  Guest downloads use `EXPORT_TEST_REDIS_URL` or the existing local `EXPORT_TEST_REDIS_SOCKET`.
- **Pin behaviour before refactoring.** Before batching a loop or changing error plumbing, add a
  test that records current behaviour (e.g. `merge_progress_tests.rs`), then refactor against it.
  Verify user-visible changes through the local HTTP API, compared with `main` in a worktree.

## 5. Decisions

### Applied

- Dictionary and search exports share one format picker and extension mapping in
  `frontend/src/utils/exportFormat.ts`. Keep it aligned with `ExportFormat::file_extension`.
  Dictionary and search TSV exports are ZIP archives. Linked pairs are plain TSV.
  Use the response filename only when it is a single filename with the expected extension.
  A missing or malformed disposition must still allow the download.

- Chat merges history, send responses and live events by message ID within the active
  thread. Only the current load may display history or acknowledge it. A send response
  can clear only the draft revision submitted with that request. Inactive call links
  never request devices or initiate signaling.

- Home Discussions pages public thread keys from all sources together in PostgreSQL.
  Count and page share one snapshot. Load previews only for the selected keys.
  Recent changes and News assign mirrored Wiki articles and native edits separate cursor
  branches (4 and 6). V5 cached pages use this ordering. The personal News test uses
  temporary tables on `LENSISKU_FEED_TEST_DATABASE_URL`.
  Home and collection text searches use the ranked search endpoint with a nonblank term.

- Activity Browse lists current entities, newest first. My feed shows personalized changes.
  The listing query uses the canonical discussion index, comment visibility policy, and current
  dictionary definitions. It filters before optional thread grouping, counts the same rows it pages,
  and breaks sort ties by kind and ID. Numbered pages reflect the current database snapshot for
  each request. Live edits can move rows between requests.
  Home and the first source tab, News, default to My feed and restore the last mode
  from local storage. Explicit /activity?feed=events and /activity?feed=news links select
  and remember the full timeline and My feed respectively. Switching modes starts a fresh
  cursor and only My feed updates the news read marker. Dictionary filters stay on results pages.
  An explicit scope=dictionary selects dictionary browsing
  with an empty query. Typing on Home defaults to dictionary results. Home and Activity share
  a source selector above the filters. Discussions groups native posts, Jbotcan, FreeForums and archived mail.
  The source dropdown preserves the Messages or Threads choice between discussion sources.
  Group after visibility, date and text filtering. Comments use their thread ID and mail uses
  its cleaned subject in the separate mail tables. Keep blank subjects independent.
  Browse selects the latest matching message. Ranked search selects the strongest match
  and retrieves bodies only after pagination.
  A query shows source counts above definitions. Keep the listing in place with zero dictionary
  matches so the user can choose another source. Old Dictionary and Activity search links
  open Home with their query and filters. Both event modes share a feed header
  with definition and discussion actions. The same discussion button
  opens the inline composer on the feed and links to the new thread page in search results.
  Activity retains its source, date and
  sort filters. Search keeps the query and source-specific settings in the URL. The dictionary
  provides its own count. Discussions, wiki and mail share one ranked set of visible documents.
  Home and Activity share a topbar field. Each page keeps its own filters and handles its own searches.
  On other pages the field opens all-source search. The navigation menu links to Home and My feed.
  Keep the selected sort visible and group date controls in one dialog. Presets apply immediately.
  One calendar and plain ISO date fields share a draft until Apply. Reject impossible dates
  and reversed typed ranges. Activity date presets include
  today and use local calendar days. Store the inclusive endpoints in the URL so shared ranges
  stay fixed. Clearing dates preserves the other filters. Reset clears filters and pagination
  while retaining the current activity source.
  Switching sources carries the current input and resets pagination. Dictionary opens Home
  with saved dictionary filters. Its tab, count and topbar search use the same validated Home
  preferences. Dictionary uses `mode=dictionary` for both search strategies. By meaning is
  the independent `semantic` filter. Explicit URL values take precedence over the saved filter,
  and missing values default to true. An empty query browses without running a semantic search.
  The logo returns to the last Home or Activity view in the current browser tab. Keep the
  source, search, filters and page in a versioned session snapshot separate from dictionary
  preferences. Build the link with the current locale and only known source query keys.
  Detail pages leave the snapshot unchanged. Activity defaults to Discussions, including legacy All links.
  Other sources open Activity with wave_source and default to relevance for a nonempty query.
  Reuse counts from ranked results when they cover every forum. Reserve a fixed space for each count
  so the source labels stay in place during loading. Retain the last total for each source
  in memory across tab changes until a new total arrives, including zero. Clear those totals
  when the viewer changes. Only fresh results drive pagination.
  Show counts even for empty searches. The mixed listing counts visible discussions, wiki and
  mail in the same scan as its total. Other views request totals without loading previews.
  Dictionary counts use Home preferences. Missing categories in a completed ranked response count as zero.
  Apply the category after ranking and optional thread grouping so counts agree with the results.
  Activity browsing continues to use literal matching.
  Bulk visibility joins readable_comment_threads, the same policy used for individual comments.
  Date sorting keeps titles out of the materialized list and retrieves them with the
  page excerpts. Fetch display markup only after pagination. Share WikiContent, DefinitionContent,
  CommentText, MailSubject and MailContent between Activity and the corresponding views.
  Cards own layout and actions. Content components own formatting so previews need no detail requests.
  The page URL carries source, search, dates, thread grouping, sort and page.

- Mail and course pages use the subject or course name as the primary heading. The catalog
  exposes the displayed tab as a screen-reader heading without adding a second visible title.
- Page metadata uses the production origin in both prerendered and client-rendered links.
  Wiki canonical URLs include the locale. Discussion links retain numeric subject IDs, excluding
  navigation state and fragments. AppTopBar keeps the 3rem header and menu target
  and 1px bottom border consistent across routes. Only standard routes show the logo.
  The Lingo catalog and levels pages place their controls in the mobile top bar and retain
  the feed header on desktop. Routes with `meta.lingoShell` select Lingo for the entire document,
  including the top bar and teleported menus. Keep the stored Aqua or Flat preference for other routes.
  The document theme scopes Nunito and the shared word bank's Lingo styles. Lingo controls
  share their palette and geometry in `frontend/tailwind.lingo.mjs`. Pressing an action or
  revealing a grade keeps the footer's layout dimensions stable.
  The same visibility flag controls the floating Create wrapper and its page clearance.
  The guest account action opens sign-in, which links to registration.
  Below 1024px the mobile menu uses the same 3rem offset. While search has focus, hide the
  trailing actions to give the field more room. Align mobile source tabs at the start with
  padding and a gap between the icon and the label column. Center the label and badge
  horizontally within that column. Keep desktop tabs centered.
  Reserve space for counts and delayed content so the footer stays clear during loading.
  Reserve the whole viewport only for a whole-page placeholder. Keep the chat composer anchored
  by giving the loading pane and message list the same flex sizing.
- Nginx serves generated HTML first and routes recognized SPA paths to the app shell.
  Unknown paths use the same shell with status 404 so Vue can localize the missing page.
  When adding a Vue route, update the Nginx fallback and run the SPA route parity test.
  Keep the separate dev proxy template in sync when deploying.
- Render the first three dictionary card bodies and notes and the first five Activity Wiki or
  definition previews at mount. Render the current lesson and collection summary, and bound
  initial News rendering to the leading rows and groups. Mount full Wiki article text immediately.
  Keep space for the flashcard list while the collection loads and render text for the first five
  visible list positions, including level headings in that limit. Flashcard summaries use
  DefinitionContent for free-text fronts, backs and notes. Keep headwords literal and let
  links open independently of the owner's card editor. Later cards wait for
  viewport proximity. If a render finishes after the target node changes, discard its result.
  For collections without levels, omit the Unassigned heading before pagination in Learn mode.
  The Learn hint describes teaching order alone in this case. Edit mode keeps the heading as a drop target.
  Arrows and drag insertion lines use the same course order. Save unassigned cards in
  flashcard position order in the same transaction as level membership changes. Both the
  collection and flashcard views read this position independently of collection item order.
  Show the flashcard Levels panel directly below the mode switch only to owners in Edit mode.
  Keep the switch available to owners of empty collections so they can create the first level.
  The route host contains child margins so a full-width header cannot move the loading frame.
- Header navigation uses disclosure buttons with native Tab order. Escape returns focus to
  the toggle, and leaving a disclosure closes it. Mobile language and theme selectors share a row
  and wrap when space runs out. The mobile course drawer is a modal dialog,
  so focus stays inside until it closes. Study shortcuts defer to navigation controls.
- The semantic graph lays out each search or overview once. Similarity sets the preferred
  edge length. The resulting two-dimensional distances are approximate. Viewport gestures
  never change the query, replace the layout or fetch a new neighbourhood. Build a nested
  sequence of dots and labels in model coordinates, keeping the anchor first. At each
  zoom level reserve space for labels in screen pixels and skip intermediate dots that
  cannot fit. A partially clipped label becomes a dot at the edge of the viewport.
  Show a maximum spanning forest at low zoom, then reveal additional similarity links when
  both endpoints fit. Export all original links and nodes, including suppressed ones.
- Dictionary search uses the full page with its advanced filters and inline results.
  Browsers can discover dictionary search through OpenSearch.
  Shared filters and their placeholders size the gaps and padding to the available column.
  Keep both mode and reset labels visible. Below 480 px the pager uses arrows and a numeric
  count, retaining localized names for assistive technology and space for the floating button.
  The docked footer background and border span the viewport. Only the pagination controls
  align with the feed column.
  Keep the full-width notice outside the centered feed column and inside the scrollable body.
  On short pages the column absorbs spare space above the notice. Long pages scroll through the
  last item and then the notice. Leave room inside the background for the floating button,
  counting the height already provided by a docked pager.
  Mount the notice after the first dictionary result skeleton clears. Reserve a stable
  number width in the mobile pager so a late page count does not move its arrows.
- Opening login preserves the current history
  entry. On success, return to that entry or replace login with the requested protected
  route, keeping its query and fragment. Direct login falls back to home.

- The root sitemap index and the legacy API endpoint share a v2 cache. Parts group 4,000
  dictionary IDs, so adding a word cannot shift later groups. Publish all five UI locales
  using the same tagged path builder as the page canonical. Omit Wiki rows, entries without
  definitions and spellings the router cannot represent. Keep the index and parts at the
  site root, with the production origin also used on dev. Each cache entry lives for one day.
- Dictionary URLs use `/{locale}/valsi/{source_tag}/{word}`. The locale controls the UI,
  the source tag identifies the headword language, and `langid` remains a translation preference.
  Nginx forwards both tagged and legacy entries to Actix for initial HTML metadata.
  Strip a final slash internally for dynamic SEO routes while keeping the query string.
  Recent Changes links carry the source tag. The entry page and SEO share a resolver that
  excludes wiki pages and requires explicit source, spelling and highlight to agree. Old links
  select the highlighted entry, numeric ID, Lojban or a sole source. Other ambiguous spellings
  show a language chooser. Switching sources clears the old highlight. Only Lojban shows word
  classes. A missing scoped entry never opens the Lojban creation form.
- Definition edits and history reverts require `edit_definition` and respect the definition's
  owner-only setting. History responses include the requesting user's revert eligibility and
  must stay out of shared caches.
- Comment Markdown retains bare `<br>` tags during sanitization so empty paragraphs from
  the editor survive posting. The comment renderer recognizes those tags as line breaks.
  Keep a quoted selection and the reply in one Markdown body. Preserve blockquote markers
  through sanitization. Type into the paragraph immediately after the quote so the
  submitted Markdown needs only a paragraph separator before the reply. Accept raw and
  HTML-escaped quote markers in comment bodies. Toggling Reply hides its editor in place
  so reopening it on the same comment preserves the draft.
- Assistant citations use the sanitized Wiki renderer for Wiki bodies. The shared Markdown
  renderer adds extra vertical spacing from whitespace tokens after parsing, which preserves
  blank lines inside code blocks and protected math without inserting HTML into the source.
- Layering, typed errors (flashcards, export), runtime-blocking fixes, set-based SQL listed above,
  SEO/locale caching, lint deny-list, guarded DB tests, quality gates in CI.
- Collection import loops (`import_json`, `import_collection_from_json`, `import_full`) are batched
  (`UNNEST … WITH ORDINALITY`) behind the pinning test `collections/import_tests.rs`. It also caught
  three bugs, now fixed: duplicate definition ids gave 500, free-content duplicates were compared
  unsanitized, and a warning printed `Some("…")`.
- `merge_anonymous_progress` keeps a level completed once it was, and completes it when the merged
  counts reach the thresholds.
- USD balance top-ups use one server-created order for one full capture. Both the
  API and the signed webhook match the stored order ID, cents, currency and owner
  when supplied. Never guess which order to settle from a user and an amount.
  A completed capture and an atomic pending-to-succeeded transition are required
  for a new credit. Repeated confirmations acknowledge the existing credit.
- Payment diagnostics use fixed messages. Provider responses are bounded to 1 MiB and
  mapped to typed errors before reaching controllers. Keep payment headers, identifiers,
  webhook content, cancellation reasons and upstream error bodies out of logs and errors.
- Both discussion URLs read the same validated identifiers. A scroll target alone
  cannot select a thread. Empty views skip the thread request, and only the latest
  response may populate the discussion after navigation. Wave root keeps the resolved
  thread ID, clears reply and scroll targets and returns to page one. Hide it at the root.
  Free discussions share the entry discussion header without a sidebar. Resolve the opening
  subject before pagination for a single thread with no linked context. An empty subject
  shows the label alone. Linked threads return null for this field.
- Direct, fill-in, word-bank and quiz grading use one database connection per answer.
  Check access and commit answer history, review history and scheduling in the same
  transaction. Preview requests leave progress unchanged. Retention refresh runs after commit.
- Classic study saves a checked quiz or typed grade on advance, including the final card or
  an explicit end-session action. Quiz, typed and word-bank feedback stays visible until the
  learner advances, regardless of correctness. Failed saves wait for a manual retry. The study page
  fills the space below the top bar and scrolls only when its content needs more room.
  Information cards and graded answers share an in-card footer for Continue or Next card.
  On tall cards the footer sticks to the bottom of the visible area. A queue can refill only after both the displayed card and
  the remaining cards are gone. A single-card review never fetches a replacement.
- Count lesson credit after a review succeeds. A grade preview can play feedback, but hearts
  and points for graded cards change only on commit. Restored anonymous attempts count toward
  lesson completion without earning XP again. Failed loads offer retry instead of completion.
- Lingo exercise mix: `utils/challenge_mix.rs` is the single assigner (quiz → word bank → listen when
  the card has audio, else a flip card). Full import applies it to levels whose items carry no
  `direction` and seeds quiz answers; owners re-run it per level/collection with
  `POST /flashcards/{levels/{id}|collections/{id}}/apply-challenge-mix` (e.g. after adding audio).
  A listen card that cannot be heard shows the translation, never the text to be assembled.
- Full export/import carries item audio as `sound_url` (a `data:audio/...;base64` URL), validated
  like uploads; a bad sound becomes an import warning, and imported audio enables the listen slot.
  Local archive courses (`archive/`, untracked) can embed theirs with `embed_audio.py`.
- Changing a card's direction re-activates progress for the sides it now uses. The progress table
  is unique per `(user, card, side)` including archived rows, so the old
  `ON CONFLICT … WHERE NOT archived DO NOTHING` left owners with no due cards after a re-mix.
- Quiz distractors for free-content cards come from the items' own text. The query used
  `SELECT DISTINCT … ORDER BY RANDOM()`, which Postgres rejects, so every quiz had no options.
- `import_full` logs failed level-prerequisite/membership inserts as warnings instead of `let _ =`.
- CI `db-tests` loads `tests/fixtures/lensisku_schema.sql` (schema + `languages`/`valsitypes`) and
  runs the selected integration modules serially on disposable PostgreSQL and Redis.
- Agent and contributor rules in one place (`AGENTS.md`, loaded through `CLAUDE.md`) plus a living
  `docs/pitfalls.md` of mistakes and their rules.
- `docs/file-formats.md`: every exchanged format is versioned, older files load, newer ones are refused.
- `scripts/check-secrets.sh` run by the pre-commit hook (`--all` scans every tracked file), and `.env.*` and
  `.claude/settings.local.json` ignored by the repo's own `.gitignore`.

### Not applied, and why
- **Splitting into many crates / an `xtask` layer checker**: large, conflict-prone churn with little
  runtime benefit; module boundaries give most of the value. Revisit if compile times hurt.
- **Compile-time-checked SQL (SQLx)**: needs a live DB or offline cache in CI; big migration.
- **Non-default rustfmt settings**: would reformat every file and ruin blame.
- **Batching `merge_anonymous_progress`**: its pinned semantics (duplicate ids count twice,
  completion judged per iteration, unknown id rolls everything back) would change; small,
  user-triggered loop.

## 7. Open items

1. `import_full` now warns on failed level inserts, but a failed statement still aborts the
   transaction, so the import fails at commit; savepoints would let it continue.
2. `tests/fixtures/lensisku_schema.sql` must be regenerated when migrations change the tables the
   DB tests use.
3. Background jobs (`background/*`) still have per-row loops; low priority.

### Bulk import jobs

One in-memory registry serves every Actix worker in the same process. Copy the event
sender under the lock and release the lock before waiting for capacity. A reader stalled
for 15 seconds loses the stream, while the import remains cancellable until it finishes.
Cancellation uses a separate single-slot channel and is checked between records.
SSE errors carry stable codes because the HTTP status has already been sent. Keep row
contents, import IDs and internal error detail out of diagnostics. Import history uses
bounded pagination and a definition ID tie-breaker for identical creation timestamps.

The browser treats each bulk import as a stream of UTF-8 data lines. Network reads are
not event boundaries. Require an explicit terminal event and consistent counts before
showing success. Preserve the cancellation ID on disconnect and the batch ID on a failed
deletion. Only show localized status and structured progress fields from the response.
