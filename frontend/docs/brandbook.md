# Lensisku brand book

This document is the **human-readable contract** for product, design, QA, and engineering. The **machine-readable source of truth** for tokens, component classes, and theme switching lives in **`frontend/tailwind.config.js`** (Tailwind `theme.extend`, `addBase`, `addComponents`, and the `buttonUiThemeLayer`). When code and this file disagree, **fix the code**—do not fork one-off colors or button styles in individual `.vue` files.

---

## 1. Goals

| Goal                           | What it means in practice                                                                                                                                                                                     |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Recognizable product**       | Glossy **Aqua** and flat **toolbar** controls are both “Lensisku”; users can switch themes without breaking layouts. **Lingo** is a separate green chunky shell (Duolingo-style), not Aqua/Flat.              |
| **Predictable actions**        | Primary flows (save, search, destructive) map to **semantic** `ui-btn--*` names, not random Tailwind color utilities on `<button>`.                                                                           |
| **Stable lists while loading** | Tab, filter, sort, and search refetches **keep the previous list on screen** until the next payload is ready, then **replace** it in one step (§8.2). Never empty the feed or drop the scrollbar mid-request. |
| **Accessible by default**      | Visible focus states (`focus-visible` / rings), icon-only controls require **accessible names** (`aria-label` or visible `label`).                                                                            |
| **Maintainable UI**            | New screens use **named patterns** from the Tailwind layer (`input-field`, `toolbar-panel`, `card-elevated`, …) and shared **`packages/ui`** primitives.                                                      |
| **No layout hacks for icons**  | Icon + text controls use **`gap-*` on the parent**—never `mr-*` / `ml-*` on icons (breaks when labels are hidden or translated).                                                                              |

---

## 2. Audience & tone

- **Primary users**: Learners and contributors around **Lojban**—dictionary search, definitions, collections, study tools, and community threads.
- **Visual tone**: **Clear, calm, tool-like**—white surfaces, blue as the primary interactive hue (`text-nav-link`, link headings), optional **Aqua** theme for a tactile, “desktop app” feel (glossy pills, GTK-inspired tabs).
- **Not**: Generic “AI dashboard” purple gradients, interchangeable system-gray cards, or unrelated display fonts in body copy.

---

## 3. Source of truth & file roles

| Asset                                   | Role                                                                                                                                                                                                                        |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **`tailwind.config.js`**                | Brand tokens (`colors.nav-link`, `fontFamily.sans`), shared **component classes** (`.btn-base`, `.aqua-base`, `.input-field`, …), **semantic button mapping** (`ui-btn--*` → aqua/flat primitives via `data-button-theme`). |
| **`tailwind.flat-buttons.mjs`**         | **Flat** theme: `.btn-flat-surface` + semantic `btn-*` palettes (imported into `tailwind.config.js`).                                                                                                                       |
| **`tailwind.aqua-buttons.mjs`**         | **Aqua** theme: `.aqua-base`, semantic `btn-aqua-*`, segment geometry helper, toggle-off shadow.                                                                                                                            |
| **`tailwind.lingo.mjs`**                | **Lingo** shell: Duolingo-style chunky `.lingo-btn*`, sidebar rail, mobile header, course cards, lesson nodes (§10.3).                                                                                                      |
| **`packages/ui/*.vue`**                 | **Reusable, mostly stateless** building blocks (`Button`, `IconButton`, `Card`, `Dropdown`, …). They must **not** import from `src/`.                                                                                       |
| **`src/components/**`\*\*               | Domain-aware UI (search, definitions, filters, Lingo study, …). Prefer composing `packages/ui` + Tailwind named classes.                                                                                                    |
| **`src/composables/useButtonTheme.ts`** | Persists `aqua` \| `flat` in `localStorage`, sets `document.documentElement.dataset.buttonTheme`.                                                                                                                           |
| **`index.html`**                        | Inline script sets `data-button-theme` before paint (avoids flash); global font loading.                                                                                                                                    |

---

## 4. Typography

- **UI font stack**: **`Open Sans`** (loaded globally), with `system-ui`, `Tahoma`, and `sans-serif` fallbacks (`theme.extend.fontFamily.sans`).
- **Base**: `html` uses `font-sans` and `antialiased` (via Tailwind base layer).
- **Glossy Aqua controls** (`.aqua-base`) inherit the same stack via `font-sans`—do not duplicate ad-hoc `font-family` in components.
- **Monospace** (messages, code paths): **JetBrains Mono** where already used in specific pages—keep monospace scoped; do not set global body to monospace.

---

## 5. Color system (high level)

- **Navigation / links**: `text-nav-link` (`#007bff`) and **active** state via `.nav-link-active` (see `NavLink`, `navbar-item`). Keep the My collections shortcut in the signed-in mobile header at every width. In Aqua, the mobile drawer shares the translucent white dropdown surface, 5 px pinstripes and shadow. Use a 1 px border, square top corners and 8 px lower corners. Keep the 44 px touch rows contiguous with rectangular blue highlights and group preferences in a silver footer. Center the language and theme selectors together in the mobile drawer, including each wrapped row. The mobile drawer uses `.nav-menu-grid` (two columns) and `.mobile-nav-row` (hover/focus only—link color comes from NavLink). The desktop **More** menu (`.nav-dropdown-panel`) hangs from its trigger and sizes to its contents (`w-max`), in one column (`.nav-menu-stack`). When logged in, **Logout** sits on the same row as **My activity and profile**. Language and button-theme controls use `NavPreferenceSelect` with toolbar button triggers, leading icons and checked options in both navigation menus. On the profile toolbar the same controls use `.nav-select-inline` inside `.page-header-actions` (right-aligned, same 24px height as a toolbar button). A single **Logout** stays outside `.btn-group` — that class pads a cluster of pills (`px-3 pt-1 pb-3`) and drops one button off the selects.
- **Semantic blues** in surfaces: borders and hovers (`border-blue-*`, `hover:border-blue-*`) for **interactive lists** (`.surface-list-row`, `.message-thread-card`, …).
- **Status**: green success, red danger, amber warning—prefer existing **badge** and **btn** semantics over new hex values. **Yellow** is reserved for **edit / apply** (`ui-btn--edit`).
- **Content-type icons**: three glyphs per concept (§5c) — one, several, and one-plus. Import from `@packages/ui`. Hues, when required, apply to all three variants of that concept: **definitions** emerald (`.fab-menu-icon--definition`, `.definition-chip`); **favorites / collections** amber (`.fab-menu-icon--collection`); **waves** purple (`.wave-icon`, `.fab-menu-icon--discussion`); **wiki** black (`.wiki-icon` / `.fab-menu-icon--wiki`, `.wiki-chip`). **Export**, including **Export results**, stays cyan (`.fab-menu-icon--export`) on the down arrow from §5b. Import and upload stay the up arrow. Do not paint those hue classes onto the icon when it sits in a tab, filter, nav link, or colored button — those inherit `currentColor`. In a plain menu, color every icon.

### 5c. Content-type icons

Every concept below has **three** glyphs. They share one hue. **One** is the single-item picture. **Several** is a different picture for a list or a set. **Create** adds a plus in the bottom-right corner, with the same strokes as Lucide `StarPlus` (`M15 18h6`, `M18 15v6`), and the plus does not join the glyph.

| Concept                      | One                                   | Several (a list, a collection, results, exporting that set)                       | Create (new instance)                                                                                                   | Hue when required                                                                                                                     |
| ---------------------------- | ------------------------------------- | --------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| **Thread**                   | `MessageSquare` (one comment)         | `MessagesSquare` (discuss, discussions tab, discussions as a source)              | `WaveCreateIcon` (plus above two waves: new wave, new discussion, new thread). A new comment stays `MessageSquarePlus`. | purple: `.wave-icon`, `.fab-menu-icon--discussion`                                                                                    |
| **Definition**               | `DefinitionIcon` (Lucide `TextQuote`) | `DefinitionsIcon` (Lucide `List`)                                                 | `DefinitionCreateIcon` (quoted gloss + plus)                                                                            | emerald: `.definition-chip`, `.fab-menu-icon--definition`                                                                             |
| **Wiki article**             | `WikiIcon` (the letter W)             | `WikisIcon` (stacked books with a W: wiki pages, the wiki book, wiki as a source) | `WikiCreateIcon` (book, plus, and W: new wiki page, into wiki)                                                          | black: `.wiki-icon`, `.fab-menu-icon--wiki`, `.wiki-chip`                                                                             |
| **Favorite / collection**    | `StarIcon` (Lucide `Star`)            | `StarsIcon` (star with the left half of a star beside it)                         | `StarCreateIcon` (Lucide `StarPlus`)                                                                                    | amber: `.fab-menu-icon--collection`                                                                                                   |
| **Entry** (valsi / headword) | `EntryIcon` (`BookA`)                 | —                                                                                 | —                                                                                                                       | blue chip: `.entry-chip`. Page title inherits text color. A new dictionary sense is **create definition**, not a separate entry-plus. |

Lingo routes omit the global search and keep page-specific search fields such as the course filter. On the public Lingo catalog, the pre-rendered mobile top bar holds the Courses and Collections tabs and sort menu. Desktop uses the same controls in the pinned feed header. Elsewhere, the shared header search names Dictionary, Discussions and Wiki across all sources. Keep the field and the surrounding navigation and account actions in place when search gains or loses focus. Below 520px the visible placeholder shortens to Search while the accessible label keeps the full scope.

Use `TabBar` and `TabButton` from `@packages/ui` for source navigation. The bar supplies the grid and frame. Buttons own their borders, focus states, optional count and split menu. The shared `.ui-tab-button`, `.ui-tab-button-link` and `.ui-tab-count` rule keeps their corners aligned. Flat counts use the same background as inactive tabs. Aqua uses Cheetah-style silver and blue surfaces with transparent counts. The page sets column proportions.

Language and theme selectors pair their selected text with `Languages` and `Palette` respectively. The decorative `.nav-select-icon` leaves the entire field clickable.

Below 1024 px the source bar uses `Bell` for News, `DefinitionsIcon` for Dictionary, `MessagesSquare` for Discussions and `WikisIcon` for Wiki. Show the localized name above the optional count and vertically center the icon beside that column. At every width, center the icon and text together within each link. When stacked, center the count under its label. Keep the split menu separate. Use the same padding and gap for every tab. Tighten both from 400px through 540px to fit one row. Below 400px, arrange the four tabs in two rows with the same centering. News omits the badge. While a count is pending, keep its last value or pulse a placeholder inside the fixed badge space. Respect reduced motion and show zero as a number. Use `ExpandChevron` for Discussions and advanced filters. Its pulse changes opacity and scale while keeping the parent control’s text color. The closed Discussions menu pulses like collapsed filters with active settings. Opening either control stops the pulse and rotates the chevron 180° over 200ms. All four sources share the `SourceTitle` layout. Text headings use responsive `.source-title` typography (1rem, 1.25rem from 640px) with a 1rem gap above and below the title and action row at every width. Keep the result range in the screen reader status region. News puts the All events / My feed selector in the heading position, with creation actions on the right. Discussions uses `ActivityFilterPanel` below its heading and actions. Its view switch fills the mobile row and aligns right on larger screens. All events / My feed and Messages / Threads share the same joined buttons. Each pair marks the selected view with `aria-pressed` and updates the route on selection.

Definition event cards show source → target on one line below the full-width entry link. When only the source is known, keep it at the end of the header row.

Activity card previews fade to transparent only when the content exceeds the preview height. Keep short previews fully visible and remove the fade when keyboard focus expands the preview.

**Which variant**

1. **One** — a single thing: “In definition”, “In entry”, one wiki chip, one comment, one favorite.
2. **Several** — a set of that thing: the definitions tab (`List`), the wiki tab, the discussions tab (`MessagesSquare`), “My collections”, an empty list of that type. The activity **All** tab is Lucide `Layers`. The wave-source filter’s **All** option is Lucide `LayoutGrid`. The list glyph stays with definitions.
3. **Create** — making a new one: new definition, new wave (`WaveCreateIcon`), new wiki article, add to a collection. A new comment stays `MessageSquarePlus`.

**Rules**

1. Do not invent a fourth drawing for the same concept. “Create wiki” is `WikiCreateIcon`, not a bare `WikiIcon` and not Lucide `FilePlus`.
2. Do not substitute Lucide `BookMarked`, `BookOpen`, `Globe`, or `Globe2` for wiki, and do not use `BookA` or `TextQuote` for wiki. Discuss links, the discussions tab, and discussions as a source use Lucide `MessagesSquare`. Do not use `AudioWaveform` or `WavesHorizontal` for those.
3. A collection or course with no cover uses `PlayingCardsFanIcon` (Lucide `playing-cards-fan`). That is the cover fallback, not a dictionary entry. Amber on a star is the collection hue, not the edit-yellow button.
4. **Threads and comments:** discuss links, the discussions tab, and discussions as a source use Lucide `MessagesSquare`. A new wave, a new discussion, and a new thread use `WaveCreateIcon` (a plus above two wave lines). A new comment uses `MessageSquarePlus`. A single comment, and comment filters, use `MessageSquare`. Freeforums as a source uses Lucide `MessageCircle` (the circle bubble).
5. Source chips are always the **one** glyph: `.entry-chip`, `.definition-chip`, `.wiki-chip`, `.mail-chip`, `.jbotcan-chip`, `.freeforums-chip`.
6. In a **plain menu**, every icon takes its concept hue. Tabs, filters, nav links, and colored buttons inherit `currentColor`.
7. Exporting a file, a generated download, or a **result set** (search **Export results**) uses the down arrow in §5b (`ExportIcon` or `FileExportIcon`), with `.fab-menu-icon--export` (cyan) in a plain menu. It does not use a content-type glyph.

- **Selma'o / tags**: `.badge-definition-tag` (purple chip)—use for grammatical tags, not general emphasis.

### 5b. Transfer-direction icons (import / upload · export / download)

| Action                                 | Direction      | Approved Lucide glyphs | Import from                                                                                       |
| -------------------------------------- | -------------- | ---------------------- | ------------------------------------------------------------------------------------------------- |
| **Import** (pick file / bring data in) | Arrow **up**   | `Upload`, `FileUp`     | `ImportIcon`, `FileImportIcon` from `@packages/ui`                                                |
| **Upload** (send file to server)       | Arrow **up**   | `Upload`               | `UploadIcon` from `@packages/ui`                                                                  |
| **Export** (generate / send data out)  | Arrow **down** | `Download`, `FileDown` | `ExportIcon`, `FileExportIcon` from `@packages/ui`. Plain menus: `.fab-menu-icon--export` (cyan). |
| **Download** (save locally)            | Arrow **down** | `Download`             | `DownloadIcon` from `@packages/ui`                                                                |

**Rules**

1. **Import and upload** always use arrow-**up** icons; **export and download** always use arrow-**down** icons—do not swap them even if other products do.
2. File-oriented menus: **`FileExportIcon`** / **`FileImportIcon`**; generic upload: **`UploadIcon`**; generic export, including search **Export results**: **`ExportIcon`** (down arrow); cached downloads / attachments: **`DownloadIcon`**; file import buttons: **`ImportIcon`**. In a plain menu, the down arrow uses **`.fab-menu-icon--export`** (cyan). Nav links keep the link color. Content-type glyphs (§5c) are not substitutes for these arrows.
3. Voting, reorder, and unrelated arrows (`ArrowUp`, `ArrowDown`, …) are **out of scope**.
4. ESLint blocks direct `@lucide/vue` use of `Upload`, `Download`, `FileUp`, `FileDown`, and `Import`; **`packages/ui/icons/transferIcons.ts`** is the only re-export site. Do not use Lucide’s `Import` glyph (it is a down arrow).

---

## 6. Button system (three families)

Lensisku dictionary chrome uses **Aqua** or **Flat** (user toggle). **Lingo** (`/lingo`, collection lingo study) uses a separate **chunky** family (§10.3) with `data-button-theme="lingo"` while the route is active. The saved dictionary preference applies again on exit.

### 6.1 Theme switch: Aqua vs Flat

- Stored as `lensisku.buttonTheme` in `localStorage`; mirrored on **`html[data-button-theme="aqua"]`** or **`flat`** (default **flat** if unset).
- **`index.html`** runs a small script before Vue boots so the first paint uses the correct primitive classes.
- **Does not apply** to Lingo shell controls (`.lingo-btn*`, `.lingo-icon-btn`, lesson nodes, course cards).

### 6.2 Primitives

| Family            | Base class                                                                           | Character                                                                                               |
| ----------------- | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- |
| **Glossy / Aqua** | `.aqua-base` (+ `btn-aqua-*` fills) — `tailwind.aqua-buttons.mjs`                    | 3D, high-gloss, strong shadow; **primary chrome** for “hero” actions when Aqua theme is on.             |
| **Flat**          | `.btn-base` → `.btn-flat-surface` (+ semantic `btn-*`) — `tailwind.flat-buttons.mjs` | 2D, bordered, subdued; default for **inline**, **toolbar**, and **list** actions when Flat theme is on. |

#### 6.2a Flat theme: layered model (machine source: `tailwind.config.js`)

Flat controls share one interaction recipe; **only palette + label color** change per role.

| Layer                | Class                                    | Responsibility                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| -------------------- | ---------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Geometry**         | `.btn-base`                              | Pill shape, padding, border radius, disabled opacity, default outer shadow, `cursor-pointer`, press nudge (`active:scale-x`).                                                                                                                                                                                                                                                                                                                                                |
| **Surface + motion** | `.btn-flat-surface`                      | `@apply btn-base`. **Default** gradient on `::before` and **hover/active** gradient on `::after` (opacity crossfade ~220ms). Both layers use **`z-index: -1`** so they paint **behind** all in-flow label text (including unwrapped text nodes—no `z-index` on icons only). **Active** swaps `::after` to the darker `--bf-*` pair. Border on the root tracks hover/active. **Focus**: `ring-2` + `--bf-ring`. **`prefers-reduced-motion`**: shorten the opacity transition. |
| **Embossed neutral** | `.btn-empty`                             | **Not** `.btn-flat-surface`: **inset** emboss on the root; same **`::before` / `::after`** stacking (`z-index: -1`) for hover/active fills.                                                                                                                                                                                                                                                                                                                                  |
| **Role / hue**       | `btn-get`, `btn-update`, `btn-delete`, … | Set **text color** + `--bf-*` tokens. Most hues use a **shared generator** (`100/50` → `200/100` → `300/200` stops, borders `400`→`600`→`700`). **CTA** (`btn-insert`, `btn-reaction-active`) and **soft** rows (`btn-market`, `btn-action`, `btn-reaction`) set custom `--bf-*` explicitly.                                                                                                                                                                                 |

**Do not** use Tailwind’s `enabled:hover:*` on flat primitives for fills that must apply to **`<a>` / `RouterLink`**: `:enabled` does not match anchors. The flat layer uses **`:hover:not(:disabled)`** etc. on `.btn-flat-surface` so buttons and links behave the same.

### 6.3 Semantic API for components: `ui-btn--*`

Application code and **`Button.vue`** / **`IconButton.vue`** should use **semantic** classes whose names start with **`ui-btn--`** (or pass `variant="neutral"` etc., which resolves to `ui-btn--neutral`). Each **role** maps to **one flat primitive** (`btn-*`) and **one aqua primitive** (`btn-aqua-*`) in `buttonThemeClassMap` inside **`tailwind.config.js`** (authoritative list).

**Prefer canonical role names** in new code; **legacy synonyms** stay in the map so older templates keep working.

| Action role                   | Canonical class                                      | Typical use                                                                                           |
| ----------------------------- | ---------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| **Read / open / navigate**    | `ui-btn--read`                                       | Links, “open”, export/download, neutral forward. _Legacy:_ `ui-btn--get`.                             |
| **Edit / apply**              | `ui-btn--edit`                                       | Save / apply / bulk-edit — **yellow** (`btn-update` / `btn-aqua-yellow`). _Legacy:_ `ui-btn--update`. |
| **Create / add**              | `ui-btn--create`                                     | Submit new entity, add row. Often paired with **`ui-btn--primary`** (same mapping).                   |
| **Delete / remove**           | `ui-btn--delete`                                     | Destructive removal. _Synonym:_ `ui-btn--remove` (same mapping).                                      |
| **Dismiss / cancel**          | `ui-btn--cancel`                                     | Close modal, secondary “no”. _Synonym:_ `ui-btn--dismiss`.                                            |
| **Toolbar / filter chrome**   | `ui-btn--toolbar`                                    | Compact toggles, reset filters (`Button variant="toolbar"`). _Legacy:_ `ui-btn--aqua-default`.        |
| **Neutral / low emphasis**    | `ui-btn--empty`                                      | Deselect, clipboard, embossed default.                                                                |
| **Neutral (tinted)**          | `ui-btn--neutral`, `neutral-muted`, `neutral-slate`  | Secondary pills, back links, muted actions.                                                           |
| **Pagination back / forward** | `ui-btn--back`, `ui-btn--forward`                    | Prev/next page. _Legacy:_ `previous`, `next`.                                                         |
| **Continue**                  | `ui-btn--continue`                                   | Resume flow (maps like read/get).                                                                     |
| **Market / commerce**         | `ui-btn--market`                                     | Rose / market styling.                                                                                |
| **History / versions**        | `ui-btn--history`                                    | Version list, purple history.                                                                         |
| **Insert / inline add**       | `ui-btn--insert`                                     | Add to selection, blue insert.                                                                        |
| **Link / outbound**           | `ui-btn--link`                                       | Blue link-style.                                                                                      |
| **Accent (activity)**         | `ui-btn--accent-purple`                              | “View activity” and similar.                                                                          |
| **Generic action (pink)**     | `ui-btn--action`                                     | Promotional / emphasis CTA.                                                                           |
| **Reply**                     | `ui-btn--reply`                                      | Thread reply.                                                                                         |
| **Reaction**                  | `ui-btn--reaction`, `reaction-active`                | Toggle reactions.                                                                                     |
| **Auth**                      | `ui-btn--auth-login`, `auth-signup`                  | Login vs signup emphasis.                                                                             |
| **Status**                    | `ui-btn--success`, `error`, `warning`, `danger-rose` | Result / alert / destructive rose.                                                                    |
| **Revert**                    | `ui-btn--revert`                                     | Undo to old revision — **amber** (yellow reserved for edit).                                          |
| **Study grading**             | `study-correct`, `study-wrong`                       | Flashcard / Lingo result.                                                                             |
| **Warning shades**            | `warning`, `warning-orange`, `warning-yellow`        | Caution; orange/amber vs decorative **yellow** (`warning-yellow` / `palette-yellow`).                 |
| **Sort / palette**            | `sort-*`, `palette-*`                                | Rotating colors in lists (see map).                                                                   |
| **Segmented group**           | `ui-btn--group-item`                                 | Inner segment (with `.btn-group` / `.btn-group-forced`).                                              |
| **Special**                   | `ui-btn--fab`, `toggle`                              | FAB and toggle have extra rules in the same Tailwind layer.                                           |

**Rules**

1. Prefer **`<Button variant="…">`** or **`<IconButton button-classes="…">`** over raw `class="btn-aqua-emerald"` in new code—keeps theme switching coherent.
2. **Account / profile toolbars**: pair **read** (`ui-btn--read`, e.g. change password) with **edit** (`ui-btn--edit`). Do not use **`ui-btn--warning-*`** for routine account actions—they read as caution chrome.
3. **Yellow = edit (at most one per cluster)**: `ui-btn--edit` / `ui-btn--update` use yellow. Decorative yellow (`ui-btn--warning-yellow`, `ui-btn--palette-yellow`) shares that hue. In any **toolbar**, **`.btn-group`**, or **`.btn-group-forced`**, show **at most one** yellow control—never two edits, or edit beside `warning-yellow` / `palette-yellow`. Prefer amber/orange for secondary caution actions in the same row.
4. **Flat theme**: major empty-state CTAs may still use **`ui-btn--*`**; do not mix random `bg-blue-600` full-width buttons unless using an existing pattern (e.g. `.btn-panel-primary` for specific panels).
5. **Icon-only**: must have **`aria-label`** (or visible text). `IconButton` derives `aria-label` from `ariaLabel` or `label`.
6. **Button groups** use equal top and bottom padding to center the controls beside standalone buttons. In Aqua, the group owns the outer corners and single dividers. Each button keeps its own surface and shadows. Sort controls use the silver surface with blue for the pressed choice. **Grouped view switches** use `ui-btn--group-item` with `neutral` for the selected view and `toolbar` for the others, as in Collection detail and Discussions. Bind the variant and accessible state to the same selection. In the collection toolbar, center each wrapped row and omit unavailable actions so they take up no space.
7. **Selected text choices** show one checkmark alongside the selected styling. Use `aria-pressed`, `aria-selected` or `aria-checked` on buttons according to their role. Choice links use `.ui-choice-link` with `aria-current="page"`. The shared styles draw the check automatically, skipping controls with icons, images or switch thumbs. Keep ordinary navigation links outside this pattern.

#### Choosing a button size

Use `variant` for the action and `size` for its place in the layout. The shared `Button` in `@packages/ui` provides both sizes in Flat and Aqua.

| Size           | Height at the default font size | Use                                                                 |
| -------------- | ------------------------------- | ------------------------------------------------------------------- |
| `md` (default) | 24 px                           | Compact toolbar controls, filters and list actions                  |
| `lg`           | 40 px                           | The main submit action beside a 40 px field or at the end of a form |

Entry pages and definition cards use separate compact `toolbar` buttons in wrapping rows. Keep labels neutral and color the icons. Use yellow for Edit, purple for History, emerald for Add, Comment and Translate, sky blue for linking, red for Delete and Unlink, and slate for Discuss definition.

Use `.compact-toolbar-action` for the Definitions menu, Start a discussion and New wiki page. The Wiki heading links to the Lensisku wiki editor with `WikiCreateIcon`. Below 640 px these actions use 40 px square icon buttons with accessible labels. Entry discussion and alert controls use `Button variant="toolbar" size="md"` with visible labels and an inline count at every width. Standard Aqua action buttons share a convex glass surface. Curve both reflections inside the edges and keep them behind the label. Tint the inset shadows with the action hue. Reserve neutral edges for silver and gray buttons. Use the separate `toolbar` variant for header actions and filters. It has a flatter silver gradient and straight internal seams in joined groups. Keep discussion counts centered in a 16 px badge with 4 px clearance above and below. Neutral, dismiss, inactive toggle and navigation buttons use convex silver. They turn blue while pressed, expanded or selected. Use the semantic variants even for icon-only buttons. Reserve explicit colors for actions such as grading, creation and deletion. Floating Create uses `Button variant="toolbar-pink" size="lg"` with a white plus in a 40 px circle. The floating Wiki action keeps its 48 px circle. Keep the ellipsis on the menu. Library places the Learn link beside Add in the header, with both actions below the title on phones.

Definition and comment card icon actions use the same `toolbar` surface at 24 px high on every screen. Omit `.compact-toolbar-action` on cards so the icons stay compact on phones. Play uses the same silver and pressed blue finish in a 24 px circle.

Dictionary and Activity share the text-only `FilterResetButton` at every width. For Activity and News, use compact toolbar controls. Pair a 24 px `<Input size="sm">` with a default-size `Button` using `variant="read"`. Put the submit button immediately after the field and keep them on one line. On narrow screens retain the search icon and localized accessible name. Use `ToolbarSelectDropdown` and `ToolbarSelectDropdownItem` for source and sort choices.

Use `PaginationComponent compact` when the result range already appears above the list. Dock it in the feed footer. Keep the four arrow buttons and editable page number on one line at 320 px. Give each arrow a localized accessible name. At the `lg` breakpoint and above, show the same labels beside all four arrows. Enter in the page field jumps directly to that page.

### 6.4 When Aqua vs Flat “wins”

- Users choose **Aqua** for nostalgia / gloss; **Flat** for calmer, flatter UI.
- QA should verify **both** themes on any change that touches `ui-btn--*` or `btn-aqua-*` / `btn-*` primitives.

---

## 7. Forms & inputs

- Text fields: **`.input-field`**, **`.textarea-field`** (inner shadow, blue focus ring). Search fields keep the shared 1px ring around the 1px border and skip the extra header `:focus-visible` outline.
- Use **`.ui-btn--toolbar`** for both direct actions and ellipsis menus. `Button variant="toolbar"`, the default `Dropdown` trigger and `ToolbarSelectDropdown trigger-icon="ellipsis"` all supply it. Within each theme they share the same border, radius, shadow, padding, type and 24 px height. Keep these styles on the shared class. **`.dropdown-action-trigger`** handles menu layout only. In compact mobile triggers, `ToolbarSelectDropdown` centers the label icon and ellipsis with flex alignment. Wider triggers keep single-line text truncation.
- Filter and value selectors use **`.dropdown-trigger`** with a chevron and an inset field shadow.
- Aqua menus share a translucent pinstriped surface across `.dropdown-menu-panel` and `.dropdown-floating-panel`. Use `ToolbarSelectDropdownItem` for menu rows. Its `.dropdown-menu-item` shows a pale selection and a deeper blue highlight on hover or keyboard focus. Set `aria-pressed` on each selectable row. The shared item reserves a right-aligned checkmark in both themes so labels stay aligned. Multiselect rows keep a light highlight for rich labels and checkboxes.
- Password fields: **`.input-field-password-toggle`** for the eye toggle; pair with **`pr-10`** on the input.
- File picking: **`.file-input-label`** pattern for accessible focus rings.
- **Do not** recreate `rounded-full border border-gray-300 shadow-inner` ad hoc—use the classes above.

---

## 7b. Toggles & banners

- Aqua checkboxes use a raised silver box, a glossy blue checked box with an even-width white tick matching the original native control, and a dash for mixed selection. Use `Checkbox` for form values. For a decorative SVG inside a toggle button, add `.ui-check-indicator` and set `aria-pressed` or `aria-checked` on the button. Keep the SVG for flat and forced-color modes.
- **Threaded / flat discussion toggle** (checkbox + track): **`toggle-switch-peer-track`** on the visual track; put **`peer sr-only`** on the `<input>` (see `DefinitionLinkDiscussion.vue`). Uses **`bg-nav-link`** when checked (not raw `bg-blue-600`).
- **Footer modal** iOS toggle: **`.toggle-switch`** + **`.toggle-switch-thumb`** (see `FooterComponent.vue`).
- **Anonymous progress banner** CTAs: **`.anon-banner-cta`** plus **`ui-btn--*`**; dismiss: **`.anon-banner-dismiss`**.

---

## 8. Layout & shells

| Class                                                       | Use                                                                                                                                                                                                                                        |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `.app-header-bar`                                           | Sticky top chrome (logo, nav, auth).                                                                                                                                                                                                       |
| `.page-loading-overlay`                                     | Full-screen loading veil (auth bootstrap).                                                                                                                                                                                                 |
| `.content-loading-overlay`                                  | In-region veil over a `relative` parent (filter/search refresh).                                                                                                                                                                           |
| `.route-view-freeze` + `.route-progress`                    | Path-change overlay in App: sharp snapshot plus a top progress bar (not query/tabs).                                                                                                                                                       |
| `.auth-page-shell` / `.auth-form-card` / `.auth-glass-card` | Login, signup, password flows.                                                                                                                                                                                                             |
| `.toolbar-panel` + `.toolbar-row`                           | Search + filter toolbars. Dictionary, its loading skeleton and Discussions share `FilterPanel.vue` at all widths.                                                                                                                          |
| `.page-section-title`                                       | In-page H1-style tool titles.                                                                                                                                                                                                              |
| `.empty-state-panel`                                        | Zero-state blocks.                                                                                                                                                                                                                         |
| `.feed-page` / `__header` / `__body` / `__footer`           | Dictionary full-height feeds: pad owner is `__body` (`px-3 pt-3`).                                                                                                                                                                         |
| `.page-header-shell` + stack / body / title-row (§8.1)      | Catalog & detail page intro cards (`PageHeader.vue`). Gaps are **named classes**, not ad-hoc `gap-*` in pages.                                                                                                                             |
| `.lingo-main-inner`                                         | Lingo **width** shell only (`max-w-[1056px]`). **No** padding.                                                                                                                                                                             |
| Lingo + `feed-page`                                         | Pad owner: `.lingo-main-inner .feed-page__body` (`px-4 pt-4 pb-4 lg:px-6`) in `tailwind.lingo.mjs`.                                                                                                                                        |
| `.lingo-feed-layout`                                        | Shell has **no** horizontal pad so `__scroll`’s scrollbar is flush to the edge. Content inset via `--lingo-feed-inline-pad` on `__header-row` / `__toolbar` / `__body`. Pinned header + optional search; streak scrolls inside `__scroll`. |

**Padding rule:** one inset owner per Lingo page — never `.lingo-main-inner` **and** `__body` / `.lingo-feed-layout`.

### 8.2 Stable content while refetching (replace when ready)

Catalog and feed screens (**Courses**, **Library**, Lingo courses, and similar lists) must not flash empty while a new query runs.

| Rule                 | Practice                                                                                                                                                                                                                             |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **First paint only** | Show a full-region spinner (or skeleton) **only** before the first successful payload (`!hasLoadedOnce`).                                                                                                                            |
| **Later refetches**  | Tab switches, sort, search, and pagination **keep the previous rows** on screen. Set `aria-busy` on the list region; do **not** clear the array, swap the grid for a spinner, or collapse the scrollport.                            |
| **Atomic replace**   | When the response arrives, assign the new rows (and any chrome that belongs with them—e.g. Lingo study streak) in the same update. Use a `displayedSegment` (or equivalent) if tab-dependent chrome must not flip ahead of the list. |
| **Race safety**      | Increment a request id; ignore stale responses so a slow older tab cannot overwrite a newer one.                                                                                                                                     |

Activity uses an inline `LoadingSpinner` in the empty results region on first load. During pagination and filtering, show the small inline spinner next to the status text and keep the previous list dimmed and inert until the new page arrives.

Reference: `CollectionList.vue` / `LibraryPage.vue` (`if (!hasLoadedOnce) isLoading = true`), `LingoCourses.vue` (`displayedSegment` + keep grid).

### 8.1 Page header cards (`PageHeader.vue`)

Machine source: `tailwind.config.js` (`.page-header-*`). Use these instead of one-off `gap-*` / `mb-*` in Courses, Library, collection detail, entry headers.

| Class / attr                                     | Role                                                     | Gap / spacing                                                                               |
| ------------------------------------------------ | -------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `.page-header-shell`                             | Card chrome (border, pad `p-4` / `sm:p-6`, mobile bleed) | —                                                                                           |
| `[data-margin="section"]`                        | Below-header section spacing                             | `mb-6`                                                                                      |
| `.page-header-stack`                             | Major blocks: body → meta → toolbar                      | **compact** (default): `gap-2` (0.5rem); **`data-stack-gap="comfortable"`**: `gap-4` (1rem) |
| `.page-header-body`                              | Eyebrow → title-row → description                        | `gap-2`                                                                                     |
| `.page-header-leading-row`                       | Cover + body (collection detail)                         | `gap-3` → `sm:gap-4`                                                                        |
| `.page-header-title-row`                         | Title cluster + trailing actions                         | `gap-2`, `justify-between`, wraps                                                           |
| `.page-header-split-row`                         | Split layout: leading+text \| trailing                   | `gap-4`                                                                                     |
| `.page-header-title-cluster`                     | Icon + heading + title-after                             | `gap-x-2 gap-y-1`                                                                           |
| `.page-header-trailing` / `.page-header-actions` | Trailing / toolbar button rows                           | `gap-2`                                                                                     |
| `.page-header-description`                       | Intro copy (`div` stacks `<p>`s)                         | typography; `div` adds `gap-2`                                                              |
| `.page-header-meta` (+ `-cluster` / `-trailing`) | Badges + overflow menu                                   | `gap-x-2 gap-y-2` (row); clusters `gap-x-2 gap-y-1`                                         |

**When to use `stack-gap="comfortable"`:** catalog intros (Courses, Library) and collection detail — title, blurb, and action rows need a full `1rem` between major blocks. Keep **compact** for dense entry headers.

**Anti-pattern:** `class="flex … gap-2"` (or `gap-4`) inside `#description` / `#toolbar` / `#trailing` when `.page-header-description` or `.page-header-actions` already encodes the gap.

---

## 9. Cards & lists

- **`StatCard`** displays one localized label and value. The parent owns the responsive grid. Flat uses a white card and a colored value. Aqua pairs a silver title strip with a pinstriped value area.
- **`.card-base`**, **`.card-elevated`**, **`.card-compact`**: list/detail cards; prefer **`Card.vue`** from `packages/ui` for structure.
- **`.surface-list-row`**, **`.surface-definition-compact`**: clickable rows.
- **`.message-thread-card`**, **`.link-message-title`**: mail / thread lists.

### 9.1 Collection / course cover thumbs

Collection and Lingo course covers in **frames** (list cards, course tiles, sidebar course rows, detail/study headers, edit-modal preview) are **`div` blocks with `background-image`**, not `<img>`.

| Piece                          | Class                                                               | Notes                                                                                                                                                     |
| ------------------------------ | ------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| List / edit / Lingo tile thumb | `.collection-cover-thumb`                                           | `bg-contain bg-center bg-no-repeat`; fills `.collection-card-logo`, `.collection-edit-logo`, `.lingo-course-card__media`, `.lingo-sidebar-course__media`. |
| Detail / study header thumb    | `.collection-header-cover-thumb`                                    | Same background pattern; fills `.collection-header-logo` (fixed widths aligned with the placeholder).                                                     |
| Frame / fallback               | `.collection-card-logo`, `.collection-header-logo`, `*-placeholder` | Fixed geometry so cover ↔ `PlayingCardsFanIcon` swap does not CLS.                                                                                        |

**Markup**

```html
<div
  class="collection-cover-thumb"
  aria-hidden="true"
  :style="{ backgroundImage: `url(${coverImageUrl})` }"
/>
```

- Decorative thumbs (card already named in a link/button): `aria-hidden="true"`.
- Meaningful thumbs (header/edit): `role="img"` + `:aria-label="…"`.
- Set the URL only via inline `backgroundImage` / a shared style binding — do **not** put `url(...)` into Tailwind arbitrary classes.
- Full-screen lightbox preview (`CollectionCoverLightbox`) may still use `<img>` for the enlarged photo; the **thumbnail trigger** stays a background `div`.
- Probe load/error with `new Image()` when you need a fallback icon (Lingo tiles/sidebar) or to clear an edit-modal spinner — background divs have no `@load` / `@error`.

**Do not** use `<img class="collection-cover-thumb">` or `object-contain` / `object-cover` on collection cover thumbs. Flashcard **item** images (front/back of a card) are content photos and stay `<img>` unless a separate pattern says otherwise.

---

## 10. Domain-specific patterns

### 10.1 “Waves” (comment threads)

- **New wave / new discussion / new thread**: `WaveCreateIcon` from `@packages/ui` (a plus above two wave lines). In a plain menu add `.fab-menu-icon--discussion` (purple). **New comment**: Lucide `MessageSquarePlus`. **Discuss** (entry header, linked definition, definition toolbar) and **the discussions tab**: Lucide `MessagesSquare`. Colored buttons inherit `currentColor`.
- **Wave root** (jump to root): `inline-flex items-center btn-aqua-slate` + **`Home`** icon.
- Do **not** use Lucide `Waves`, ad-hoc `Plus`, or raw `bg-blue-600` for these actions.

### 10.2 Assistant chat

- Use **`.assistant-*`** classes for the sidebar, bubbles, and composer (see Tailwind config) so the assistant stays visually isolated from the dictionary chrome.
- **Tool-step foldouts** (semantic search results in the transcript): **`.assistant-fold-details`**, **`.assistant-fold-details-nested`**, **`.assistant-fold-summary`**, **`.assistant-fold-summary-row`**, and **`.assistant-fold-details-warning`** / **`.assistant-fold-summary-warning`** for error blocks—see `AssistantThoughtStep.vue`.

### Aqua widgets

The Aqua layer in `tailwind.aqua-buttons.mjs` draws on [Cheetah GTK](https://github.com/B00merang-Project/Mac-OS-X-Cheetah) and [AquaOS](https://github.com/Protik49/aquaos-portfolio). Keep these treatments scoped to the Aqua preference.

- The header search uses the shared magnifier and an inset field with a blue focus halo. Search stays on the page. Keep the original standalone dictionary cards and their 1rem vertical gap in both themes.
- Navigation sheets use pinstripes and a blue current row. Navigation menu rows share the dropdown’s white-on-blue highlight for hover and keyboard focus. Use `.ui-view-selector` for mutually exclusive views with `aria-pressed` or `aria-selected`. Keep ordinary action groups on their existing button styles.
- Pair `.ui-window` with `.ui-window-title` for a framed dialog and silver title bar.
- Login and signup opt into `.auth-window` on the shared window frame. Use a brushed silver title, pinstripes, recessed fields, a blue default action and silver provider buttons. Keep the inline alert in the form card.
- Flashcard summaries retain the flat status colors under a light gloss. The fill matches the 12px Aqua track height.
- Spoken audio uses a silver play button with blue playback feedback. Upload previews retain native media controls.

### 10.3 Lingo (study shell) — third control family

`/lingo/*` and `/collections/:id/lingo/*` use a **Duolingo-style** shell copied from `archive/duolingo-clone`, not Aqua or Flat pills. Machine source: **`frontend/tailwind.lingo.mjs`** (merged into `tailwind.config.js`).

| Piece              | Class / meta                                                                                                                                                                                                                                                                                        | Notes                                                                                                                                                                                                                                                                                                                             |
| ------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Route shell**    | `meta.lingoShell` (+ `hideTopBar`, `hideFab`, `hideFooter`, `fullHeight`)                                                                                                                                                                                                                           | Hides Lensisku top bar / FAB / footer; `#main-child` goes full-bleed (`max-w-none`).                                                                                                                                                                                                                                              |
| **Layout**         | `LingoLayout` → chrome + `.lingo-main` → **`.lingo-main-inner`** (width only)                                                                                                                                                                                                                       | `<lg`: Lingo top bar + **drawer** (no bottom tabs — nav is sidebar-only). Desktop: **256px** rail. **Inset:** `feed-page__body` _or_ `.lingo-feed-layout` — never both.                                                                                                                                                           |
| **Chunky buttons** | `.lingo-btn` + `.lingo-btn--{default\|primary\|secondary\|danger\|warn\|locked\|ghost\|sidebar\|sidebar-active}`                                                                                                                                                                                    | Raised variants share `.lingo-raised`, a 4px lower edge and a 14px radius. The pressed state keeps the border box fixed. Sizes are 48px minimum, 56px large and 40px compact or icon. Amber means Snooze.                                                                                                                         |
| **Icon chrome**    | `.lingo-icon-btn`, `--on-green`, `--muted`; hearts readout `.lingo-hearts-badge`                                                                                                                                                                                                                    | Menu / close / back — **never** `Button` / `ui-btn--*`. Hearts: same 40px chrome as muted icon btn but a non-clickable `div`. Drawer close sits in `.lingo-drawer-toolbar` (own row).                                                                                                                                             |
| **Course tiles**   | `.lingo-course-card` + `__media` / `__title` / `__desc` / `__active-badge`; `--active`                                                                                                                                                                                                              | Top-aligned fixed slots (cover → 2-line title → 2-line desc). Cover in `__media` is a **background `div.collection-cover-thumb`** (§9.1), not `<img>`. **Current course:** sky border + in-card green badge with **Dumbbell** (same as Learn), not clone Check. `aria-current`. Not `variant="neutral"`.                          |
| **Lesson ladder**  | `.lingo-lesson-node` + `--open` / `--locked`; name `.lingo-lesson-label` (+ `--locked`)                                                                                                                                                                                                             | 70×70 circle, `border-b-8`. Level **name always under the node** (2-line clamp). `LingoLayout fill` + scrollable feed. **No streak** here (empty `#aside`). Owners: **Edit** → flashcards. No levels → one implicit lesson.                                                                                                       |
| **Unit banner**    | `.lingo-unit-banner`                                                                                                                                                                                                                                                                                | Green strip; Continue uses `.lingo-btn--secondary`.                                                                                                                                                                                                                                                                               |
| **Study**          | Full-bleed chrome + `.lingo-study-chrome-inner`; title `.lingo-study-lesson-title`; each row `.lingo-study-mascot` + `.lingo-study-question-bubble` (caret in gap); reply `.lingo-study-question-row--reply` (sprite right, caret end) + `.lingo-study-reply-bubble` → `.lingo-study-answer-bubble` | Dialogue stagger: question row `pr-*`, reply row `pl-*`. Question sprites `lin1`/`lif1`/`bla1`; answer `lin5`/`lif7`/`bla5`. Check fills reply. Footer: `.lingo-study-footer*` + rate `.lingo-btn*`; correct/wrong copy is `.lingo-study-footer-feedback` (**`gap-2`**, not ad-hoc flex). Spoken clips: **shared audio** (§10.4). |
| **Modal**          | `.lingo-modal-*` + `LingoModal.vue`                                                                                                                                                                                                                                                                 | Study discussions etc. — thick slate border, `.lingo-icon-btn` close. **Not** `ModalComponent` / Aqua `Button`.                                                                                                                                                                                                                   |

Lingo content uses locally served Nunito Variable with Open Sans and system fallbacks. The top bar and catalog controls retain the shared Open Sans stack. Catalog tabs share spare space as horizontal padding up to 16px per side, keeping the 40px sort slot fixed. Use bold labels, extra-bold actions and lesson titles, 8px control gaps, 16px feed insets (24px on desktop) and 16px card corners. The study footer reserves a 48px action row and a 40px metadata row in every state. Keep the 40px top bar targets aligned with the rest of the site. The [Open UI tactile button reference](https://github.com/21ar/open-ui/blob/main/guides/references/1737040752/DESIGN.md) informs the press treatment. With reduced motion only the lower edge changes.

**Rules**

1. Inside Lingo chrome (sidebar, course grid, ladder, study check/next), use **`.lingo-*` only** — do not wrap those controls in `packages/ui` `Button` / `IconButton` with Aqua/Flat themes. Lingo shares the menu position and height of `AppTopBar.vue`. Omit the logo and place catalog or level controls between the menu and logout below 1024 px.
2. Lensisku **modals** opened from Lingo (create level, add cards, delete confirm) may still use **`ui-btn--*`** — they are dictionary tooling, not lesson chrome.
3. Use `lingoColors` from `tailwind.lingo.mjs` via Tailwind’s `lingo-*` colors. Use `green-500` with white labels for study actions (`--secondary`) and active catalog tabs. Blue marks alternate actions (`--primary`) and selection. Use pale green and red for grading feedback.
4. When adding a new Lingo control, extend **`tailwind.lingo.mjs`** and document the class in this section — do not scatter one-off `border-b-4` utilities in Vue files.
5. **Do not** add `px-*` / `pt-*` / `pb-*` on page roots inside `LingoLayout` to “fix” spacing — change the pad owner (`.feed-page__body` under Lingo, or `.lingo-feed-layout`) in `tailwind.lingo.mjs`.

### 10.4 Shared spoken audio (`AudioPlayer`)

All dictionary / collection / Lingo **spoken** clips go through **one** `HTMLAudioElement` (`frontend/src/composables/useSharedAudio.ts`). `AudioPlayer.vue` is only UI + fetch/cache; it must not call `new Audio()`.

| Behavior                                  | Rule                                                                                                                    |
| ----------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| New play while another clip is audible    | Current clip **fades out** (~140ms), then the new `src` starts on the same element.                                     |
| Overlapping requests during fade          | **Single-slot mini-queue** — the latest request wins; older pending plays are dropped.                                  |
| UI `isPlaying`                            | Only the **owner** whose clip is active is playing; others clear when ownership moves.                                  |
| Auto-play (study)                         | Call exposed `play()` (force start). Button click uses toggle (pause if this owner is active).                          |
| Lesson SFX (correct / incorrect / finish) | Stay on `useLingoStudySfx` (Web Audio / separate short players) — do not route those through the spoken shared element. |

**Do not** create per-component `HTMLAudioElement`s for valsi / collection item sounds.

---

## 11. Motion & seasons

- Respect **`prefers-reduced-motion`** where transitions are decorative (see `style.css` for toggles). **Flat** `.btn-flat-surface` and **`.btn-empty`** shorten the **gradient overlay** opacity transition when reduced motion is requested.
- Seasonal effects (e.g. winter snowflakes) must use **`aria-hidden="true"`** on decorative containers.

---

## 12. Anti-patterns (do not ship)

- One-off **`bg-*` / `text-*`** on buttons that should use **`ui-btn--*`** or **`Button`**.
- **Margin on icons** inside flex button rows—use **`gap-*`**.
- New **hex colors** in Vue for things that already have a **named class** in `tailwind.config.js`.
- **`packages/ui`** importing **`src/`**—forbidden.
- On **Lingo** pages: wrapping menu / close / course cards / study Check in **`Button` `variant="neutral"`** (Aqua gloss “mutilates” Duolingo chunky controls)—use **`.lingo-btn*` / `.lingo-icon-btn`** instead (§10.3).
- Showing the Lensisku **top bar or FAB** on `/lingo` routes—set **`meta.lingoShell`** (and hide flags) on the route.
- Stacking **two content insets** (padding on `.lingo-main-inner` plus `__body` / `.lingo-feed-layout`) — pick one pad owner in `tailwind.lingo.mjs`.
- **Emptying a feed mid-refetch** (clearing the list or swapping it for a spinner on tab/sort/search)—keep previous content and **replace when ready** (§8.2).

---

## 13. QA checklist (quick)

- [ ] New buttons use **`Button` / `IconButton`** or documented **`ui-btn--*`** + primitives.
- [ ] Both **`data-button-theme="flat"`** and **`aqua`** look acceptable for the touched screen (skip for pure Lingo chrome — use §10.3 checklist instead).
- [ ] Lingo routes: no Lensisku top bar / FAB; menu and close are flat `.lingo-icon-btn`; desktop rail is 256px; **one** content pad owner (`feed-page__body` or `.lingo-feed-layout`), not `.lingo-main-inner`.
- [ ] Icon-only controls have **`aria-label`** (or visible label).
- [ ] Focus visible on keyboard navigation (tab through interactive elements).
- [ ] No new raw duplicate of **`input-field`** styling for standard text inputs.
- [ ] Tab / sort / search refetch: previous list stays visible (scrollbar intact) until the new payload replaces it (§8.2).

---

## 14. Evolution

- **Adding a new semantic button**: extend **`buttonThemeClassMap`** with both **aqua** and **flat** primitive targets, then document the intent here in §6.3 (role row + legacy synonym if any).
- **Renaming for clarity**: keep **legacy** keys in the map when renaming (e.g. `get`→`read`) so third-party forks and old strings do not break.
- **Adding a new surface**: add a **single** class in `tailwind.config.js` and reuse—avoid scattering the same 6 Tailwind utilities across files.

---

## Summary for marketing & QA

Lensisku’s UI is **white, blue-linked, tool-oriented**, with an optional **Aqua** theme for glossy controls. **Buttons are not random colors**: they follow **`ui-btn--*`** semantics mapped in Tailwind. **Typography** is **Open Sans** globally. Tests should always include **both** button themes when verifying anything that looks like a button, tab, or toolbar.

**Lingo** (`/lingo/…`, collection ladder + study) is a separate product shell: white mobile bar with green catalog selection, fixed left rail on desktop, **chunky bottom-border buttons** (no Aqua gloss). QA: confirm the Lensisku top bar and pink FAB are **hidden**, sidebar fits on mobile drawer and desktop rail, and Check/Continue study buttons stay green/rose chunky pills—not metallic Aqua circles.
