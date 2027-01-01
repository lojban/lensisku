/**
 * Lingo (Duolingo-clone) theme layer.
 * Chunky 2D controls with thick bottom borders — not Aqua gloss or Flat pills.
 * Imported into `tailwind.config.js` `addComponents`. See `docs/brandbook.md` §10.3.
 */

export const lingoColors = {
  ink: '#3c3c3c',
  muted: '#626262',
  line: '#e5e5e5',
  green: '#58cc02',
  depth: '#46a302',
  'on-green': '#173800',
  selected: '#ddf4ff',
  correct: '#d7ffb8',
  wrong: '#ffdfe0',
}

export function buildLingoThemeLayer() {
  return {
    // Keep borders in the box while pressed so wrapping controls never reflow.
    '.lingo-raised': {
      '@apply rounded-lingo border-2 border-b-4 transition-colors active:bg-clip-padding active:border-b-transparent motion-safe:active:translate-y-0.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sky-700 focus-visible:ring-offset-2 disabled:pointer-events-none':
        {},
    },
    '.lingo-btn': {
      '@apply inline-flex min-h-12 cursor-pointer select-none items-center justify-center gap-2 whitespace-nowrap rounded-lingo border-2 px-4 py-2 text-sm font-extrabold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sky-700 focus-visible:ring-offset-2 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50':
        {},
    },
    '.lingo-btn--default': {
      '@apply lingo-raised border-lingo-line bg-white text-lingo-muted hover:bg-neutral-100': {},
    },
    // Existing variant names distinguish blue actions from green study actions.
    '.lingo-btn--primary': {
      '@apply lingo-raised border-sky-600 bg-sky-400 text-sky-950 hover:bg-sky-300': {},
    },
    '.lingo-btn--secondary': {
      '@apply lingo-raised border-lingo-depth bg-lingo-green text-lingo-on-green hover:brightness-105':
        {},
    },
    '.lingo-btn--danger': {
      '@apply lingo-raised border-rose-800 bg-rose-700 text-white hover:bg-rose-800': {},
    },
    '.lingo-btn--warn': {
      '@apply lingo-raised border-amber-600 bg-amber-400 text-amber-950 hover:bg-amber-300': {},
    },
    '.lingo-btn--locked': {
      '@apply lingo-raised border-neutral-300 bg-neutral-200 text-lingo-muted': {},
    },
    '.lingo-btn--ghost': {
      '@apply border-0 border-transparent bg-transparent text-slate-500 hover:bg-slate-100': {},
    },
    '.lingo-btn--sm': {
      '@apply h-10 min-h-10 px-3 py-1 text-xs': {},
    },
    '.lingo-btn--lg': {
      '@apply min-h-14 px-6 text-base': {},
    },
    '.lingo-btn--icon': {
      '@apply h-10 w-10 min-h-10 min-w-10 shrink-0 p-0': {},
    },
    '.lingo-btn--rounded': {
      '@apply rounded-full': {},
    },
    /** Sidebar nav row (inactive). */
    '.lingo-btn--sidebar': {
      '@apply h-[52px] w-full justify-start rounded-lingo border-2 border-transparent bg-transparent px-4 text-lingo-muted transition-none hover:bg-slate-100':
        {},
    },
    /** Sidebar nav row (active) — sky outline like the clone. */
    '.lingo-btn--sidebar-active': {
      '@apply h-[52px] w-full justify-start rounded-lingo border-2 border-sky-400 bg-lingo-selected px-4 text-sky-800 transition-none hover:bg-sky-500/20':
        {},
    },
    /** Course row in the Lingo rail: cover + title + description. */
    '.lingo-btn--sidebar-course': {
      '@apply h-auto min-h-0 w-full items-center justify-start gap-2 rounded-lingo border border-transparent bg-transparent px-1.5 py-1.5 text-left text-slate-600 normal-case tracking-normal transition-none hover:bg-slate-100':
        {},
    },
    '.lingo-btn--sidebar-course-active': {
      '@apply h-auto min-h-0 w-full items-center justify-start gap-2 rounded-lingo border border-sky-400 bg-lingo-selected px-1.5 py-1.5 text-left text-sky-800 normal-case tracking-normal transition-none hover:bg-sky-500/20':
        {},
    },

    '.lingo-sidebar-course__media': {
      '@apply flex h-10 w-10 shrink-0 items-center justify-center overflow-hidden rounded-lg border border-neutral-200 bg-neutral-50':
        {},
    },
    '.lingo-sidebar-course__copy': {
      '@apply flex min-w-0 flex-1 flex-col justify-center gap-0.5 self-stretch': {},
    },
    /** Title-only rows: vertically center against the cover thumb. */
    '.lingo-sidebar-course__copy--solo': {
      '@apply justify-center': {},
    },
    '.lingo-sidebar-course__title': {
      '@apply block min-w-0 truncate text-sm font-bold leading-snug text-inherit': {},
    },
    '.lingo-sidebar-course__desc': {
      '@apply block min-w-0 truncate text-xs font-normal leading-snug text-slate-500': {},
    },

    '.lingo-btn--sidebar-course-active .lingo-sidebar-course__desc': {
      '@apply text-sky-800': {},
    },

    /** Icon-only chrome (menu, close, back) — never Aqua/Flat pills. */
    '.lingo-icon-btn': {
      '@apply inline-flex h-10 w-10 shrink-0 cursor-pointer items-center justify-center rounded-lg border-0 bg-transparent p-0 text-inherit transition-colors hover:bg-black/10 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-green-500 focus-visible:ring-offset-2':
        {},
    },
    '.lingo-icon-btn--on-green': {
      '@apply text-white hover:bg-white/20 focus-visible:ring-white': {},
    },
    '.lingo-icon-btn--muted': {
      '@apply text-slate-500 hover:bg-slate-100 focus-visible:ring-green-500': {},
    },
    /**
     * Hearts readout — same shell as `.lingo-icon-btn` / header back, but not a control
     * (no hover fill, no focus ring). Pair with `.icon-btn-header-back--compact` on study.
     */
    '.lingo-hearts-badge': {
      '@apply lingo-icon-btn min-w-10 cursor-default gap-0.5 px-1.5 text-sm font-bold text-rose-500 hover:bg-transparent focus-visible:ring-0 focus-visible:ring-offset-0':
        {},
    },
    /**
     * Course rail. Drawer body on small screens (full width of the drawer).
     * Desktop placement (sticky, beside the column, not the viewport edge)
     * lives on `.lingo-shell-cluster > .lingo-sidebar-rail`.
     */
    '.lingo-sidebar-rail': {
      '@apply flex h-full w-full flex-col border-r-2 border-slate-200 bg-white px-2': {},
    },
    '.lingo-sidebar-nav': {
      /* Desktop rail needs its own top inset; drawer gets that from `.lingo-drawer-toolbar`. */
      '@apply flex min-h-0 flex-1 flex-col gap-y-1 overflow-y-auto pt-2 pb-2 lg:pt-3 lg:pb-3': {},
    },
    /** Divides “all courses” from the recent/popular course list. */
    '.lingo-sidebar-nav__separator': {
      '@apply my-2 shrink-0 border-t-2 border-slate-200': {},
    },
    /** Pushes the classic-collections link to the bottom of the rail. */
    '.lingo-sidebar-nav__spacer': {
      '@apply min-h-2 flex-1': {},
    },

    /**
     * Full-width scrollport (scrollbar on the viewport edge).
     * The cluster is the rail + page column, centered, so the rail stays
     * against the column even when that pair is inset from the viewport.
     */
    '.lingo-shell-scroll': {
      '@apply min-h-0 w-full flex-1 overscroll-y-contain bg-white': {},
      overflowX: 'hidden',
      overflowY: 'auto',
    },
    '.lingo-shell-cluster': {
      display: 'grid',
      gridTemplateColumns: 'minmax(0, 1056px)',
      justifyContent: 'center',
      width: '100%',
      '@screen lg': {
        gridTemplateColumns: '256px minmax(0, 1056px)',
        width: 'max-content',
        maxWidth: '100%',
        marginInline: 'auto',
        justifyContent: 'start',
      },
    },
    '.lingo-shell-cluster > .lingo-sidebar-rail': {
      '@screen lg': {
        position: 'sticky',
        top: '0',
        zIndex: '40',
        alignSelf: 'start',
        height: '100svh',
        width: '256px',
      },
    },

    /**
     * Page column beside the rail. No left inset: the rail is in the same row.
     * Width cap is the cluster grid (256 + 1056), not padding.
     */
    '.lingo-main': {
      '@apply min-h-0 min-w-0 pb-0': {},
    },
    /**
     * Width shell only (no padding). Height follows the page so the shell
     * scrollport can grow. Inset lives on `.lingo-feed-layout`, not here.
     */
    '.lingo-main-inner': {
      '@apply mx-auto flex w-full max-w-[1056px] flex-col': {},
    },
    /**
     * Fill+scroll Lingo pages (`feed-page` + `FeedPageBody`): body is the pad owner.
     * Slightly roomier than dictionary `px-3 pt-3`, with bottom breath (no FAB gutter).
     */
    '.lingo-main-inner .feed-page__header': {
      '@apply px-4 lg:px-6': {},
    },
    '.lingo-main-inner .feed-page__body': {
      '@apply px-4 pt-4 pb-4 lg:px-6': {},
    },
    '.lingo-main-inner .feed-page__pagination': {
      '@apply px-4 pr-4 lg:px-6': {},
    },
    /**
     * Persistent mobile / tablet tab bar — always reachable under lg.
     * Do not `@apply lg:hidden` here (responsive variants in addComponents can
     * collapse to unconditional `display:none`).
     */
    '.lingo-bottom-nav': {
      '@apply fixed inset-x-0 bottom-0 z-50 flex h-[4.25rem] items-stretch justify-around gap-0 border-t-2 border-slate-200 bg-white px-1':
        {},
      paddingBottom: 'env(safe-area-inset-bottom, 0px)',
      '@media (min-width: 1024px)': {
        display: 'none',
      },
    },
    '.lingo-bottom-nav-item': {
      '@apply flex min-w-0 flex-1 flex-col items-center justify-center gap-0.5 px-1 py-1 text-xs font-medium text-slate-500 no-underline transition-colors':
        {},
    },
    '.lingo-bottom-nav-item--active': {
      '@apply text-green-600': {},
    },
    /**
     * Shared Lingo card surface (not chunky clone borders).
     * No padding: callers add their own (`StudyStreak` uses `.card-streak` pad).
     */
    '.lingo-card': {
      '@apply rounded-2xl border-2 border-lingo-line bg-white': {},
    },
    /**
     * Course pick tile (clone: courses/card.tsx) — plain button, not ui-btn.
     * Top-aligned fixed slots (media → title → desc) so a grid of cards stays even.
     * Active = currently selected course (clone Check); smaller corner badge + sky border.
     */
    '.lingo-course-card': {
      '@apply relative flex h-full min-h-[217px] min-w-0 w-full cursor-pointer flex-col items-center justify-start lingo-card p-4 text-left transition-colors hover:border-sky-400 hover:bg-sky-50 focus-visible:outline-sky-700 disabled:pointer-events-none disabled:opacity-50 lg:min-w-[200px]':
        {},
    },
    '.lingo-course-card--active': {
      '@apply border-sky-400 bg-lingo-selected': {},
    },
    '.lingo-course-card__media': {
      '@apply relative mt-1 flex h-[70px] w-[93px] shrink-0 items-center justify-center overflow-hidden rounded-lg border border-neutral-200/80 bg-neutral-50 shadow-sm':
        {},
    },
    /**
     * Current-course mark — direct child of the card button (inside padding).
     * Dumbbell matches Learn / “actively studying this course”.
     */
    '.lingo-course-card__active-badge': {
      '@apply absolute right-3.5 top-3.5 z-10 flex h-7 w-7 items-center justify-center rounded-lg bg-green-600 text-white shadow-sm':
        {},
    },
    '.lingo-course-card__copy': {
      '@apply mt-3 flex w-full min-w-0 flex-col items-center gap-1 px-0.5 text-center': {},
    },
    /** Two-line title slot (always reserved) with ellipsis. */
    '.lingo-course-card__title': {
      '@apply w-full min-h-[2.75rem] overflow-hidden text-base font-extrabold leading-snug text-lingo-ink line-clamp-2':
        {},
    },
    /** Three-line description slot (always reserved, even when empty) with ellipsis. */
    '.lingo-course-card__desc': {
      '@apply card-description w-full min-h-[3.75rem] overflow-hidden text-center leading-snug line-clamp-3':
        {},
    },
    /** Unit / collection banner on the learn ladder. */
    '.lingo-unit-banner': {
      '@apply flex w-full flex-col gap-4 rounded-xl bg-green-500 p-5 text-white shadow-md shadow-green-600/25 sm:flex-row sm:items-center sm:justify-between':
        {},
    },
    /**
     * Guest “log in to save progress” strip — white/gray (not amber warning).
     * Layout utilities stay on the Vue host; chrome lives here.
     */
    '.lingo-guest-save-alert': {
      '@apply rounded-xl border-2 border-neutral-200 bg-white text-slate-700 shadow-sm shadow-slate-200/50':
        {},
    },
    '.lingo-guest-save-alert__copy': {
      '@apply min-w-0 flex-1 text-center text-xs font-bold text-slate-600 sm:text-left sm:text-sm':
        {},
    },

    /** Ladder lesson circle (clone: secondary / locked + border-b-8). */
    '.lingo-lesson-node': {
      '@apply flex h-[70px] w-[70px] shrink-0 items-center justify-center rounded-full border-2 border-b-8 transition-[transform,box-shadow] duration-150':
        {},
    },
    /**
     * Open node. Hue comes from `--lingo-node-h` (hash of the ladder index).
     * Saturation and lightness stay at the old green-500 / green-600 pair.
     */
    '.lingo-lesson-node--open': {
      '@apply text-white active:border-b-0': {},
      backgroundColor: 'hsl(var(--lingo-node-h, 142) 71% 45%)',
      borderColor: 'hsl(var(--lingo-node-h, 142) 76% 36%)',
    },
    '.lingo-lesson-node--open:hover': {
      backgroundColor: 'hsl(var(--lingo-node-h, 142) 71% 40%)',
    },
    /** Current-lesson progress ring; same hue as the node inside it. */
    '.lingo-lesson-progress': {
      stroke: 'hsl(var(--lingo-node-h, 142) 71% 60%)',
    },
    '.lingo-lesson-node--locked': {
      '@apply border-neutral-400 bg-neutral-200 text-neutral-400 active:border-b-0': {},
    },
    /**
     * Level name under a ladder node — always visible (not hover-only).
     * Wide enough for a short sentence of context, clamped to three lines.
     * Mobile stays narrower so a zig-zag node near the edge is not clipped.
     */
    '.lingo-lesson-label': {
      '@apply mt-1.5 w-[11rem] max-w-[11rem] break-words text-center text-xs font-bold leading-snug text-neutral-700 line-clamp-3 sm:w-[14rem] sm:max-w-[14rem]':
        {},
    },
    '.lingo-lesson-label--locked': {
      '@apply text-neutral-400': {},
    },
    /** Owner gear beside a lesson node — flat, not Aqua. */
    '.lingo-lesson-menu-trigger': {
      '@apply lingo-icon-btn lingo-icon-btn--muted h-8 w-8 rounded-full': {},
    },
    /** Drawer panel chrome. */
    '.lingo-drawer-panel': {
      '@apply fixed left-0 top-0 z-[101] flex h-full w-[min(100%,16rem)] flex-col overflow-y-auto bg-white shadow-xl lg:hidden':
        {},
    },
    /** In-flow close row (not absolute overlay) — brandbook: `.lingo-icon-btn`, no Aqua pills. */
    '.lingo-drawer-toolbar': {
      '@apply flex shrink-0 items-center justify-end border-b border-slate-200 px-3 py-2': {},
    },
    '.lingo-drawer-backdrop': {
      '@apply fixed inset-0 z-[100] bg-black/50 lg:hidden': {},
    },
    /**
     * Courses / levels / leaderboard shell.
     * The scrollport is `.lingo-shell-scroll` (viewport edge). This shell does not
     * scroll. Content inset uses `--lingo-feed-inline-pad` on header / toolbar / `__body`.
     */
    '.lingo-feed-layout': {
      '@apply flex w-full flex-col gap-8': {},
      overflow: 'visible',
      '--lingo-feed-inline-pad': '1rem',
      '--lingo-feed-aside-w': '368px',
      '--lingo-feed-col-gap': '3rem',
      '@screen lg': {
        '--lingo-feed-inline-pad': '1.5rem',
      },
    },
    /** Non-header pages: light vertical breath (inline pad is on `__body`). */
    '.lingo-feed-layout:not(.lingo-feed-layout--with-header)': {
      paddingTop: '0.5rem',
      paddingBottom: '0.5rem',
    },
    /**
     * Body wrapper. Scrolling happens on `.lingo-shell-scroll`, not here,
     * so the scrollbar stays on the viewport edge.
     */
    '.lingo-feed-layout__scroll': {
      '@apply min-w-0': {},
      overflow: 'visible',
    },
    /** Header + optional toolbar, stuck to the top of the shell scrollport. */
    '.lingo-feed-layout__pin': {
      position: 'sticky',
      top: '0',
      zIndex: '30',
      backgroundColor: '#fff',
    },
    /**
     * DOM: aside then main. Owns the content inline pad (not the scroller).
     * Mobile `flex-col`: streak first. Desktop `flex-row-reverse`: main | aside.
     */
    '.lingo-feed-layout__body': {
      '@apply flex w-full flex-col gap-6 pb-4 lg:flex-row-reverse lg:gap-12 lg:pb-6': {},
      paddingLeft: 'var(--lingo-feed-inline-pad)',
      paddingRight: 'var(--lingo-feed-inline-pad)',
    },
    /** Header flush under app bar; gap lives on toolbar / scroll body. */
    '.lingo-feed-layout--with-header': {
      '@apply gap-0': {},
    },
    '.lingo-feed-layout--with-header:not(.lingo-feed-layout--with-toolbar) .lingo-feed-layout__scroll':
      {
        '@apply pt-3 lg:pt-6': {},
      },
    /**
     * Pinned full-bleed header stripe. Content inset on `__header-row`.
     */
    '.lingo-feed-layout__header-band': {
      '@apply relative z-40 shrink-0 bg-white py-2 lg:z-50': {},
      boxShadow: 'inset 0 -2px 0 0 rgb(226 232 240), 0 4px 12px -6px rgb(15 23 42 / 0.12)',
    },

    '.lingo-feed-layout__header-row': {
      '@apply relative z-[1] flex w-full min-w-0 items-center gap-2': {},
      paddingLeft: 'var(--lingo-feed-inline-pad)',
      paddingRight: 'var(--lingo-feed-inline-pad)',
      '@screen lg': {
        gap: 'var(--lingo-feed-col-gap)',
      },
    },
    '.lingo-feed-layout__header-row > :first-child': {
      '@apply min-w-0 flex-1': {},
    },
    '.lingo-feed-layout__header-aside': {
      '@apply w-auto shrink-0': {},
      '@screen lg': {
        width: 'var(--lingo-feed-aside-w)',
      },
    },
    /** Pinned search / filters — same inline pad as body content. */
    '.lingo-feed-layout__toolbar': {
      '@apply shrink-0 py-3': {},
      paddingLeft: 'var(--lingo-feed-inline-pad)',
      paddingRight: 'var(--lingo-feed-inline-pad)',
    },
    // Shared controls in the catalog, teleported menus and embedded dialogs.
    'html[data-button-theme="lingo"]': {
      fontFamily: '"Nunito Variable", "Open Sans", system-ui, sans-serif',
      color: lingoColors.ink,
      '& .app-header-bar': { '@apply border-slate-200 bg-white': {} },
      '& [class*="ui-btn--"]': {
        '@apply lingo-btn lingo-btn--default lingo-btn--sm': {},
      },
      '& .dropdown-menu-panel': {
        '@apply rounded-xl border-2 border-b-4 border-slate-200 shadow-none': {},
      },
      '& .input-field': {
        '@apply rounded-lingo border-2 border-lingo-line shadow-none focus:border-sky-700 focus:ring-sky-700':
          {},
      },
    },
    /** Courses / collections switch on the Lingo catalog. */
    /** Same 40px height as `.lingo-icon-btn` so the header row does not CLS with sort. */
    '.lingo-catalog-tabs': {
      '@apply inline-flex h-10 w-fit max-w-full items-stretch self-center overflow-hidden rounded-lingo border-2 border-b-4 border-lingo-line bg-white':
        {},
      boxSizing: 'border-box',
    },
    '.lingo-catalog-tabs__tab': {
      '@apply cursor-pointer border-0 bg-transparent px-4 py-0 text-xs font-bold uppercase tracking-wide text-lingo-muted hover:bg-slate-50 focus-visible:outline-green-700 focus-visible:-outline-offset-2':
        {},
    },
    '.lingo-catalog-tabs__tab + .lingo-catalog-tabs__tab': {
      '@apply border-l-2 border-lingo-line': {},
    },
    '.lingo-catalog-tabs__tab--active': {
      '@apply bg-lingo-green text-lingo-on-green hover:bg-lingo-green': {},
    },
    /** Native sort menu, same chunky shell as `.lingo-btn`. */
    '.lingo-select__control': {
      appearance: 'none',
      WebkitAppearance: 'none',
      height: '2.75rem',
      width: '100%',
      maxWidth: '100%',
      cursor: 'pointer',
      '@apply rounded-lingo border-2 border-lingo-line': {},
      borderBottomWidth: '4px',
      backgroundColor: '#fff',
      backgroundImage:
        "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='16' height='16' viewBox='0 0 24 24' fill='none' stroke='%2364748b' stroke-width='2.5' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m6 9 6 6 6-6'/%3E%3C/svg%3E\")",
      backgroundRepeat: 'no-repeat',
      backgroundPosition: 'right 0.75rem center',
      backgroundSize: '1rem',
      padding: '0 2.25rem 0 0.875rem',
      fontSize: '0.875rem',
      fontWeight: '700',
      color: 'rgb(64 64 64)',
      '@screen sm': {
        width: 'auto',
        minWidth: '14rem',
      },
    },
    '.lingo-select__control:focus': {
      outline: 'none',
      boxShadow: '0 0 0 2px #fff, 0 0 0 4px rgb(34 197 94)',
    },
    /** Levels toolbar — flex only; L/R inset is on `__header-row`. */
    '.lingo-levels-header': {
      '@apply flex w-full items-center justify-between gap-3': {},
    },

    /** Progress + streak: above main on small screens; right rail on lg. */
    '.lingo-feed-layout__aside': {
      '@apply w-full shrink-0 lg:w-[368px] lg:self-start': {},
    },
    '.lingo-feed-layout__main': {
      '@apply relative min-w-0 flex-1': {},
    },

    /** Empty / placeholder panels inside Lingo. */
    '.lingo-panel': {
      '@apply w-full lingo-card p-4 text-center text-lingo-muted': {},
    },

    /**
     * Fixed footer shell (clone `footer.tsx`) — Tailwind spacing scale only (`h-28` /
     * `lg:h-36`). Action and meta rows stay 48px and 40px so Check↔Rate does not CLS.
     */
    '.lingo-study-footer--compact': {
      '@apply h-28': {},
    },
    '.lingo-study-footer--roomy': {
      '@apply h-28 lg:h-36': {},
    },
    /** Same max-w as `.lingo-study-chrome-inner`; packs to the bottom of the shell. */
    '.lingo-study-footer-chrome': {
      '@apply mx-auto box-border flex h-full min-h-0 w-full max-w-[600px] flex-col items-stretch justify-end gap-y-2 overflow-hidden px-2 py-1.5 sm:px-3':
        {},
    },
    /** Three equal action cells; Check shares the third cell with Easy. */
    '.lingo-study-rate-row': {
      '@apply flex h-12 w-full shrink-0 items-center gap-2': {},
    },
    /** Equal-width flex cells (Forgot | Good | Easy/Check, Too difficult | Too easy | Continue). */
    '.lingo-study-rate-row .lingo-btn': {
      '@apply h-full min-h-12 sm:text-sm': {},
    },
    '.lingo-study-rate-row > *': {
      '@apply min-w-0 flex-1 basis-0': {},
    },
    /**
     * Correct / wrong status copy in the first rate cell (not a `.lingo-btn`).
     * Icon + label use parent `gap-2` — same rule as `.lingo-btn` (brandbook §1 / §10.3).
     */
    '.lingo-study-footer-feedback': {
      '@apply flex h-full min-w-0 items-center justify-start gap-2': {},
    },
    '.lingo-study-footer-feedback__icon': {
      '@apply h-4 w-4 shrink-0 sm:h-5 sm:w-5': {},
    },
    '.lingo-study-footer-feedback__label': {
      '@apply min-w-0 text-xs font-bold sm:text-sm': {},
    },
    '.lingo-study-footer-feedback--correct': {
      '@apply text-green-900': {},
    },
    '.lingo-study-footer-feedback--wrong': {
      '@apply text-rose-800': {},
    },
    '.lingo-study-footer--correct': {
      '@apply border-transparent bg-lingo-correct': {},
    },
    '.lingo-study-footer--wrong': {
      '@apply border-transparent bg-lingo-wrong': {},
    },
    '.lingo-study-footer--idle': {
      '@apply border-slate-200 bg-white': {},
    },
    /**
     * Graded result copy in the meta row, right after the discuss button. Fixed h-9 with a
     * two-line clamp, so a long "Correct solution" never grows the footer (no CLS).
     */
    '.lingo-study-footer-result': {
      '@apply flex h-9 min-w-0 flex-[1_1_0%] items-center justify-center gap-2 overflow-hidden': {},
    },
    '.lingo-study-footer-result__text': {
      '@apply m-0 line-clamp-2 min-w-0 text-center text-xs font-bold leading-tight sm:text-sm': {},
    },
    '.lingo-study-footer-solution__label': {
      '@apply ms-1.5 font-bold text-rose-800': {},
    },
    '.lingo-study-footer-solution__text': {
      '@apply ms-1 break-words font-bold text-rose-700': {},
    },
    '.lingo-study-footer-meta__discuss--wrong': {
      '@apply !text-rose-600 hover:!text-rose-700': {},
    },
    '.lingo-study-footer-meta': {
      '@apply grid h-10 w-full shrink-0 grid-cols-[auto_1fr_auto] items-center gap-2': {},
    },
    /** Graded: flex row — discuss button, then the result message (same h-10, no CLS). */
    '.lingo-study-footer-meta--graded': {
      '@apply flex justify-start': {},
    },
    '.lingo-study-footer-meta__prompt': {
      '@apply min-w-0 truncate text-center text-xs font-medium text-slate-500 sm:text-xs': {},
    },
    /**
     * Duo-style clickable hint tokens on the stimulus line.
     */
    '.lingo-hint-phrase': {
      '@apply inline': {},
    },
    '.lingo-hint-token': {
      '@apply relative inline cursor-pointer rounded-sm border-0 border-b border-dashed border-slate-400 bg-transparent px-0 py-0 text-inherit [font:inherit] leading-[inherit] hover:border-sky-500 hover:text-sky-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-sky-500':
        {},
    },
    /** Sized by its text, not the word: max-content up to 20rem / viewport.
     *  `--lingo-hint-shift` (set in LingoHintPhrase) nudges it inside the viewport;
     *  the arrow counter-shifts so it stays over the word. Overlay only: no CLS. */
    '.lingo-hint-popover': {
      '@apply absolute bottom-full left-1/2 z-40 mb-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-start text-sm font-semibold leading-snug text-slate-800 shadow-md shadow-slate-200/80':
        {},
      width: 'max-content',
      maxWidth: 'min(20rem, calc(100vw - 1rem))',
      whiteSpace: 'normal',
      overflowWrap: 'break-word',
      transform: 'translateX(calc(-50% + var(--lingo-hint-shift, 0px)))',
    },
    '.lingo-hint-popover__arrow': {
      '@apply absolute left-1/2 top-full h-0 w-0 border-x-[6px] border-t-[6px] border-x-transparent border-t-white drop-shadow-[0_1px_0_rgba(148,163,184,0.5)]':
        {},
      transform: 'translateX(calc(-50% - var(--lingo-hint-shift, 0px)))',
    },

    /** Clone lesson title (`quiz.tsx` h1). */
    '.lingo-study-lesson-title': {
      '@apply shrink-0 text-center text-xl font-extrabold text-lingo-ink lg:text-start lg:text-3xl':
        {},
    },
    /**
     * Study dialogue rows: mascot + bubble.
     * Question and reply use different LTD prefixes (`lin` / `lif` / `bla`).
     * Caret sits in the gap (not clipped by the scroll stack).
     * Opposite-side inset so Q/A rows stagger like a chat dialogue.
     */
    '.lingo-study-question-row': {
      '@apply flex items-center gap-x-3 sm:gap-x-4': {},
    },
    /** Question (sprite left): leave room on the right. */
    '.lingo-study-question-row:not(.lingo-study-question-row--reply)': {
      '@apply pr-12 sm:pr-16 lg:pr-20': {},
    },
    /** Reply (sprite right): leave room on the left. */
    '.lingo-study-question-row--reply': {
      '@apply pl-12 sm:pl-16 lg:pl-20': {},
    },
    /** Portrait LTD icons: fixed box + background image (avoids CLS from late image layout). */
    '.lingo-study-mascot': {
      '@apply h-16 w-14 shrink-0 bg-contain bg-center bg-no-repeat sm:h-20 sm:w-[4.25rem] lg:h-[88px] lg:w-[72px]':
        {},
    },
    /** Stimulus / reply speech bubble. */
    '.lingo-study-question-bubble': {
      '@apply relative z-0 min-w-0 flex-1 rounded-xl border border-neutral-200/90 bg-white px-4 py-2 text-sm text-neutral-700 shadow-sm shadow-slate-200/50 lg:text-base':
        {},
    },
    /**
     * Speech-bubble caret toward the mascot (in the row gap).
     * Raw borders — @apply on ::before is flaky across Tailwind builds.
     */
    '.lingo-study-question-bubble::before': {
      content: '""',
      position: 'absolute',
      left: '-0.75rem',
      top: '50%',
      width: '0',
      height: '0',
      borderLeft: '8px solid transparent',
      borderRight: '8px solid transparent',
      borderTop: '8px solid #e5e5e5',
      transform: 'translateY(-50%) rotate(90deg)',
      zIndex: '1',
    },
    /**
     * Empty reply invite (mascot on the right). Caret flips to point at the sprite.
     * Reserved two-line body so the bubble is not a smashed one-liner before Check.
     */
    '.lingo-study-reply-bubble': {
      '@apply flex items-center': {},
    },
    '.lingo-study-reply-bubble::before': {
      content: '""',
      position: 'absolute',
      left: 'auto',
      right: '-0.75rem',
      top: '50%',
      width: '0',
      height: '0',
      borderLeft: '8px solid transparent',
      borderRight: '8px solid transparent',
      borderTop: '8px solid #e5e5e5',
      transform: 'translateY(-50%) rotate(-90deg)',
      zIndex: '1',
    },
    '.lingo-study-reply-invite': {
      '@apply w-full min-h-[2.75rem] text-sm leading-snug sm:min-h-[3rem] sm:text-base': {},
    },
    /** Revealed answer — same bubble geometry as the reply invite (no layout jump). */
    '.lingo-study-answer-bubble': {
      '@apply border-green-200 bg-green-50/80': {},
    },
    '.lingo-study-answer-bubble::before': {
      content: '""',
      position: 'absolute',
      left: 'auto',
      right: '-0.75rem',
      top: '50%',
      width: '0',
      height: '0',
      borderLeft: '8px solid transparent',
      borderRight: '8px solid transparent',
      borderTop: '8px solid #bbf7d0', // green-200
      transform: 'translateY(-50%) rotate(-90deg)',
      zIndex: '1',
    },
    '.lingo-study-answer-label': {
      '@apply mb-0.5 text-[10px] font-bold uppercase tracking-wide text-green-700 sm:text-xs': {},
    },
    /** Borderless field inside the reply bubble (two-line tall like the empty invite). */
    '.lingo-study-reply-input': {
      '@apply w-full min-h-[2.75rem] resize-none border-0 bg-transparent p-0 text-center text-sm leading-snug shadow-none outline-none ring-0 focus:border-0 focus:outline-none focus:ring-0 sm:min-h-[3rem] sm:text-base':
        {},
    },
    /**
     * Listen-tap (Duo challenge-listenTap): big speaker + optional slow (½×) control.
     */
    '.lingo-study-listen-prompt': {
      '@apply flex flex-wrap items-end justify-center gap-3 sm:gap-4': {},
    },
    '.lingo-study-listen-speaker': {
      '@apply relative inline-flex h-16 w-16 cursor-pointer items-center justify-center rounded-2xl border-2 border-b-4 border-sky-500 bg-sky-400 text-white transition-colors hover:bg-sky-400/90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sky-400 focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 active:border-b-2 active:translate-y-px sm:h-20 sm:w-20':
        {},
    },
    '.lingo-study-listen-speaker--slow': {
      '@apply h-12 w-12 rounded-xl sm:h-14 sm:w-14': {},
    },
    /** Compact speaker inside question/answer bubbles (not the big listen-tap control). */
    '.lingo-study-listen-speaker--inline': {
      '@apply h-9 w-9 rounded-xl sm:h-10 sm:w-10': {},
    },
    '.lingo-study-listen-speaker--playing': {
      '@apply bg-sky-500': {},
    },
    '.lingo-study-listen-speaker__icon': {
      '@apply h-8 w-8 sm:h-9 sm:w-9': {},
    },
    '.lingo-study-listen-speaker--slow .lingo-study-listen-speaker__icon': {
      '@apply h-5 w-5 sm:h-6 sm:w-6': {},
    },
    '.lingo-study-listen-speaker--inline .lingo-study-listen-speaker__icon': {
      '@apply h-4 w-4 sm:h-5 sm:w-5': {},
    },
    '.lingo-study-listen-speaker__rate': {
      '@apply absolute bottom-1 right-1 text-[10px] font-black leading-none sm:text-xs': {},
    },
    /** Canonical (tersmu) line under the revealed correct answer. */
    '.lingo-study-canonical': {
      '@apply mt-1.5 flex flex-col gap-0.5 border-t border-slate-200/80 pt-1.5': {},
    },
    '.lingo-study-canonical__label': {
      '@apply flex items-center gap-1 text-[10px] font-semibold uppercase tracking-wider text-slate-400':
        {},
    },
    '.lingo-study-canonical__value': {
      '@apply code-snippet-inline select-text text-left': {},
    },
    /**
     * Quiz assist (Duo challenge-assist): full-width numbered choices under the prompt bubble.
     * Select then Check — not instant-submit tiles.
     */
    '.lingo-study-quiz-list': {
      '@apply flex w-full flex-col gap-2 sm:gap-3': {},
    },
    '.lingo-study-quiz-choice': {
      '@apply flex w-full min-h-[3.25rem] cursor-pointer select-none items-center gap-3 lingo-raised border-lingo-line bg-white px-3 py-2.5 text-left text-sm font-bold text-slate-700 hover:bg-sky-50 disabled:opacity-80 sm:min-h-[3.5rem] sm:gap-4 sm:px-4 sm:text-base':
        {},
    },
    '.lingo-study-quiz-choice--selected': {
      '@apply border-sky-400 bg-lingo-selected text-sky-900 hover:bg-lingo-selected': {},
    },
    '.lingo-study-quiz-choice--correct': {
      '@apply border-lingo-depth bg-lingo-correct text-green-900 hover:bg-lingo-correct': {},
    },
    '.lingo-study-quiz-choice--wrong': {
      '@apply border-rose-400 bg-lingo-wrong text-rose-900 hover:bg-lingo-wrong': {},
    },
    '.lingo-study-quiz-choice__num': {
      '@apply flex h-7 w-7 shrink-0 items-center justify-center rounded-md border-2 border-slate-200 bg-white text-xs font-bold text-slate-500 sm:h-8 sm:w-8 sm:text-sm':
        {},
    },
    '.lingo-study-quiz-choice--selected .lingo-study-quiz-choice__num': {
      '@apply border-sky-400 text-sky-700': {},
    },
    '.lingo-study-quiz-choice--correct .lingo-study-quiz-choice__num': {
      '@apply border-green-500 text-green-700': {},
    },
    '.lingo-study-quiz-choice--wrong .lingo-study-quiz-choice__num': {
      '@apply border-rose-400 text-rose-700': {},
    },
    '.lingo-study-quiz-choice__label': {
      '@apply min-w-0 flex-1 text-center [overflow-wrap:anywhere]': {},
    },
    '.lingo-study-quiz-choice__image': {
      '@apply mx-auto max-h-20 w-full object-contain sm:max-h-24': {},
    },
    /**
     * Word-bank assemble (Duolingo-style): answer line in the reply bubble + chip tray below.
     * Classic flashcards also render this panel. Keep its compact geometry outside Lingo.
     */
    '.lingo-study-wordbank-line': {
      '@apply flex w-full min-h-[2.75rem] flex-wrap content-center items-center justify-center gap-1.5 border-b-2 border-dashed border-slate-300 pb-1 sm:min-h-[3rem] sm:gap-2':
        {},
    },
    '.lingo-study-wordbank-line-placeholder': {
      '@apply w-full select-none text-center text-sm text-slate-400 sm:text-base': {},
    },
    '.lingo-study-wordbank-bank': {
      '@apply flex flex-wrap justify-center gap-1.5 sm:gap-2': {},
    },
    'html[data-button-theme="lingo"] .lingo-study-wordbank-bank': {
      '@apply gap-2': {},
    },
    '.lingo-study-wordbank-chip': {
      '@apply relative inline-flex cursor-pointer select-none items-center justify-center bg-white px-3 py-1.5 text-sm font-bold text-slate-700 hover:bg-sky-50 hover:border-sky-300':
        {},
    },
    ':where(html:not([data-button-theme="lingo"])) .lingo-study-wordbank-chip': {
      '@apply min-h-9 rounded-xl border-2 border-b-4 border-slate-200 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sky-400 focus-visible:ring-offset-1 disabled:pointer-events-none active:border-b-2 active:translate-y-px':
        {},
    },
    ':where(html[data-button-theme="lingo"]) .lingo-study-wordbank-chip': {
      '@apply min-h-11 lingo-raised border-lingo-line': {},
    },
    '.lingo-study-wordbank-chip--selected': {
      '@apply border-sky-400 bg-sky-50 text-sky-800 hover:bg-sky-100': {},
    },
    'html[data-button-theme="lingo"] .lingo-study-wordbank-chip--selected': {
      '@apply border-sky-400 bg-lingo-selected text-sky-900 hover:bg-sky-100': {},
    },
    /** Used bank chip: keep layout slot, hide label (Duo ghost gap). */
    '.lingo-study-wordbank-chip--used': {
      '@apply pointer-events-none border-transparent bg-slate-100 text-transparent shadow-none hover:bg-slate-100':
        {},
    },
    '.lingo-study-wordbank-chip--used .lingo-study-wordbank-chip__label': {
      '@apply invisible': {},
    },
    '.lingo-study-stimulus': {
      '@apply text-base font-semibold text-lingo-ink lg:text-lg': {},
    },
    /**
     * Mid-lesson encouragement (Duo “I’m so proud of you!” beat):
     * large mascot + chunky speech bubble, Continue in the study footer.
     */
    '.lingo-study-encourage': {
      '@apply flex flex-1 min-h-0 flex-col items-center justify-center gap-4 px-4 py-6 sm:gap-6':
        {},
    },
    '.lingo-study-encourage-stage': {
      '@apply relative flex w-full max-w-md items-end justify-center gap-3 sm:gap-4': {},
    },
    '.lingo-study-encourage-mascot': {
      '@apply h-36 w-28 shrink-0 bg-contain bg-bottom bg-no-repeat sm:h-48 sm:w-36 lg:h-56 lg:w-40':
        {},
    },
    '.lingo-study-encourage-bubble': {
      '@apply relative mb-8 max-w-[14rem] rounded-2xl border-2 border-slate-200 bg-white px-4 py-3 text-center text-base font-bold text-neutral-700 shadow-sm sm:mb-12 sm:max-w-[16rem] sm:px-5 sm:py-4 sm:text-lg lg:text-xl':
        {},
    },
    '.lingo-study-encourage-bubble::before': {
      content: '""',
      position: 'absolute',
      left: '-0.65rem',
      bottom: '1.25rem',
      width: '0',
      height: '0',
      borderTop: '8px solid transparent',
      borderBottom: '8px solid transparent',
      borderRight: '10px solid #e2e8f0', // slate-200
    },
    '.lingo-study-encourage-bubble::after': {
      content: '""',
      position: 'absolute',
      left: '-0.4rem',
      bottom: '1.35rem',
      width: '0',
      height: '0',
      borderTop: '6px solid transparent',
      borderBottom: '6px solid transparent',
      borderRight: '8px solid #ffffff',
    },
    /**
     * Top-anchored column (not vertically centered) so revealing the answer bubble
     * does not shove the question mid-screen (clone keeps title + bubble fixed).
     */
    '.lingo-study-lesson-stack': {
      '@apply flex w-full max-h-full min-h-0 flex-col gap-y-4 pt-2 sm:gap-y-5 sm:pt-3 lg:gap-y-6 lg:pt-4':
        {},
    },
    /** Leaderboard / list avatar ring (clone: green border circle). */
    '.lingo-avatar': {
      '@apply mr-4 flex h-12 w-12 shrink-0 items-center justify-center overflow-hidden rounded-full border-2 border-green-500 bg-green-100 text-sm font-bold text-green-700':
        {},
    },
    '.lingo-avatar img': {
      '@apply h-full w-full object-cover': {},
    },
    /**
     * Lingo dialog shell (study discussions, etc.) — not Lensisku `ModalComponent` /
     * Aqua close buttons. Pair with `LingoModal.vue`.
     */
    '.lingo-modal-backdrop': {
      '@apply fixed inset-0 z-[60] flex items-center justify-center bg-black/50 p-3 sm:p-4': {},
    },
    '.lingo-modal-panel': {
      '@apply flex max-h-[90vh] w-full max-w-2xl flex-col overflow-hidden rounded-2xl border-2 border-slate-200 bg-white shadow-lg':
        {},
    },
    '.lingo-modal-header': {
      '@apply flex shrink-0 items-center justify-between gap-3 border-b-2 border-slate-200 px-3 py-2.5 sm:px-4 sm:py-3':
        {},
    },
    '.lingo-modal-title': {
      '@apply min-w-0 truncate text-base font-bold text-neutral-700 sm:text-lg': {},
    },
    '.lingo-modal-body': {
      '@apply min-h-0 flex-1 overflow-y-auto px-3 py-3 sm:px-4 sm:py-4': {},
    },
    '.lingo-modal-footer': {
      '@apply shrink-0 border-t-2 border-slate-200 px-3 py-2.5 sm:px-4 sm:py-3': {},
    },
  }
}
