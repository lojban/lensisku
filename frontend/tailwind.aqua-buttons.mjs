/**
 * Aqua (glossy) theme: `aqua-base`, semantic `btn-aqua-*`, segment geometry, toggle shadow.
 * Imported by `tailwind.config.js` — keep machine details here, not scattered in the main config.
 */

/** Controls in a button bar (segment joins). */
export const btnGroupControlOfList = 'button, a'

/** Standalone switch track. */
const aquaToggleOffShadow =
  '0 0.375em 0.5em rgba(0, 0, 0, 0.3),' +
  '0 0.125em 0.125em hsla(0, 0%, 36.7%, 0.5),' +
  'inset 0 0.15em 0.35em rgba(255, 255, 255, 0.7),' +
  'inset 0 -0.05em 0.2em rgba(0, 0, 0, 0.06)'

/**
 * Shared aqua segment geometry for `.btn-group-forced .ui-btn--group-item` (aqua theme).
 */
export function buildAquaUiBtnGroupItemGeometry(list = btnGroupControlOfList) {
  return {
    // The semantic button owns its surface, including pressed and disabled states.
    borderRadius: 0,
    [`&:nth-child(1 of ${list})`]: {
      borderStartStartRadius: '1000px',
      borderEndStartRadius: '1000px',
    },
    [`&:nth-last-child(1 of ${list})`]: {
      borderStartEndRadius: '1000px',
      borderEndEndRadius: '1000px',
    },
    [`&:not(:nth-last-child(1 of ${list}))`]: { borderInlineEndWidth: 0 },
    '&:focus-visible': { zIndex: 1 },
  }
}

function aquaToolbar(surface, pressed) {
  return {
    ...surface,
    '@apply relative flex h-6 cursor-pointer select-none items-center justify-center gap-2 whitespace-nowrap rounded-full font-sans text-sm font-medium':
      {},
    borderWidth: '1px',
    paddingInline: 'calc(0.75rem - 1px)',
    '&:not(:disabled):is(:active, [aria-expanded="true"], [aria-pressed="true"], .active)': pressed,
    '&:focus-visible': { '@apply outline outline-2 outline-offset-2 outline-blue-500': {} },
    '&:disabled, &.disabled': { '@apply cursor-not-allowed opacity-50': {} },
  }
}

/** Glossy chrome bases (Tailwind `addBase`). */
export function buildAquaBaseLayer() {
  return {
    '.aqua-base': {
      '@apply relative flex h-6 cursor-pointer select-none items-center justify-center gap-2 whitespace-nowrap rounded-full font-sans text-sm font-medium text-black':
        {},
      isolation: 'isolate',
      paddingInline: '0.75rem',
      // Tint the inset glass with the action hue. Only the cast shadow is neutral.
      boxShadow:
        '0 0.3em 0.45em #0004,' +
        '0 0.1em 0.12em hsl(var(--aqua-hue, 215) var(--aqua-saturation, 100%) 37% / 50%),' +
        'inset 0 0.25em 0.5em hsl(var(--aqua-hue, 215) var(--aqua-saturation, 100%) var(--aqua-rim, 12%) / 80%),' +
        'inset 0 0.375em 0.5em 0.25em hsl(var(--aqua-hue, 215) var(--aqua-saturation, 100%) 37% / var(--aqua-depth, 75%))',
      '&::before, &::after': {
        content: "''",
        position: 'absolute',
        pointerEvents: 'none',
        zIndex: '-1',
        height: '33%',
      },
      '&::before': {
        insetInline: '0.4375em',
        top: '5%',
        borderRadius: '2em 2em 0.5em 0.5em',
        background: 'linear-gradient(#ffffffe6, #ffffff4d)',
      },
      '&::after': {
        insetInline: '0.625em',
        bottom: '10%',
        borderRadius: '0.75em',
        background: 'linear-gradient(#ffffff26, #ffffff73)',
        filter: 'blur(0.75px)',
      },
      '&:not(:disabled):hover': { filter: 'brightness(1.05)' },
      '&:not(:disabled):active': { filter: 'brightness(0.9)' },
      '&:focus-visible': { '@apply outline outline-2 outline-offset-2 outline-blue-500': {} },
      '&:disabled, &.disabled': { '@apply cursor-not-allowed opacity-50': {} },
      '& span:not(.sr-only)': { '@apply max-w-full truncate': {} },
    },
  }
}

/** Semantic `btn-aqua-*` fills (`addComponents`). */
export function buildAquaButtonPrimitives() {
  return {
    '.btn-aqua': { '@apply btn-aqua-silver': {} },
    '.btn-aqua-primary': { '@apply btn-aqua-blue': {} },
    '.btn-aqua-secondary': {
      '@apply btn-aqua-silver': {},
    },
    '.btn-aqua-yellow': {
      '@apply aqua-base bg-yellow-500': {},
      '--aqua-hue': '45',
    },
    '.btn-aqua-blue': {
      '@apply aqua-base bg-blue-400': {},
      '--aqua-hue': '217',
    },
    '.btn-aqua-sky': {
      '@apply aqua-base bg-sky-400': {},
      '--aqua-hue': '199',
    },
    '.btn-aqua-toolbar': aquaToolbar(aquaSilverSurface, aquaBlueSurface),
    '.btn-aqua-toolbar-pink': aquaToolbar(
      {
        color: '#fff',
        background: 'linear-gradient(#f75caa 0%, #db2777 42%, #ed4894 80%, #fa85bc)',
        borderColor: '#db2777 #c82069 #ad1859',
        boxShadow: 'inset 0 4px 3px -2px #fffd, inset 0 0 3px #93124c66',
        '&:hover': { borderColor: '#a30b52' },
      },
      {
        background: 'linear-gradient(#be185d, #db2777 60%, #f75caa)',
        boxShadow: 'inset 0 2px 4px #83184399',
      }
    ),
    '.btn-aqua-silver': {
      '@apply aqua-base': {},
      backgroundColor: '#d0d0d0',
      '--aqua-saturation': '0%',
      '--aqua-rim': '55%',
      '--aqua-depth': '20%',
      '&:not(:disabled):is(:active, [aria-expanded="true"], [aria-pressed="true"], .active)': {
        backgroundColor: '#63a1df',
        '--aqua-saturation': '100%',
        '--aqua-rim': '25%',
        '--aqua-depth': '50%',
      },
    },
    '.btn-aqua-purple': {
      '@apply aqua-base bg-purple-400': {},
      '--aqua-hue': '270',
    },
    '.btn-aqua-emerald': {
      '@apply aqua-base bg-emerald-400': {},
      '--aqua-hue': '160',
    },
    '.btn-aqua-rose': {
      '@apply aqua-base bg-rose-400': {},
      '--aqua-hue': '350',
    },
    '.btn-aqua-cornflower': {
      '@apply aqua-base bg-cornflower-400': {},
      '--aqua-hue': '219',
    },
    '.btn-aqua-orange': {
      '@apply aqua-base bg-orange-400': {},
      '--aqua-hue': '27',
    },
    '.btn-aqua-red': {
      '@apply aqua-base bg-red-400': {},
      '--aqua-hue': '0',
    },
    '.btn-aqua-amber': {
      '@apply aqua-base bg-amber-400': {},
      '--aqua-hue': '38',
    },
    '.btn-aqua-lime': {
      '@apply aqua-base bg-lime-400': {},
      '--aqua-hue': '84',
    },
    '.btn-aqua-teal': {
      '@apply aqua-base bg-teal-400': {},
      '--aqua-hue': '173',
    },
    '.btn-aqua-cyan': {
      '@apply aqua-base bg-cyan-400': {},
      '--aqua-hue': '188',
    },
    '.btn-aqua-indigo': {
      '@apply aqua-base bg-indigo-400': {},
      '--aqua-hue': '243',
    },
    '.btn-aqua-violet': {
      '@apply aqua-base bg-violet-400': {},
      '--aqua-hue': '260',
    },
    '.btn-aqua-fuchsia': {
      '@apply aqua-base bg-fuchsia-400': {},
      '--aqua-hue': '292',
    },
    '.btn-aqua-pink': {
      '@apply aqua-base bg-pink-400': {},
      '--aqua-hue': '330',
    },
    '.btn-aqua-zinc': {
      '@apply aqua-base bg-zinc-300': {},
      '--aqua-saturation': '5%',
    },
    '.btn-aqua-slate': {
      '@apply aqua-base bg-slate-400': {},
      '--aqua-hue': '215',
    },
    '.btn-aqua-gray': {
      '@apply aqua-base bg-gray-800 !text-white': {},
      '--aqua-saturation': '0%',
    },
    '.btn-aqua-white': {
      '@apply btn-aqua-silver': {},
    },
  }
}

/**
 * Pill row layout (both themes) + aqua segment hooks (`addComponents`).
 * `.btn-group-forced` uses `btnGroupControlOfList` for `:nth-child` / `:is()` selectors.
 */
export function buildAquaButtonGroupLayer() {
  const list = btnGroupControlOfList
  return {
    '.btn-group-item': {
      '@apply border rounded-full': {},
      '&:not(:disabled):active': {
        '@apply scale-x-[1.02]': {},
      },
    },
    /**
     * Default group: wrapped pill row(s), gap between actions — no horizontal scrollbar, no broken
     * segment joins when wrapping. For a single fused segment bar (filters, compact controls), use
     * `.btn-group-forced`.
     */
    '.btn-group': {
      /* Equal shadow gutters keep grouped controls centered beside standalone buttons. */
      '@apply flex flex-wrap items-center gap-2 min-w-0 overflow-visible px-3 py-2': {},
    },
    /** Fused segment control at every breakpoint (spacing + item joins; use where wrapping must stay one bar). */
    '.btn-group-forced': {
      '@apply items-center gap-0 overflow-visible px-3 py-2': {},
      [`& > :nth-child(1 of ${list})`]: {
        '@apply rounded-l-full': {},
      },
      [`& > :nth-last-child(1 of ${list})`]: {
        '@apply rounded-r-full': {},
      },
      [`& > :is(${list}):not(:nth-last-child(1 of ${list}))`]: {
        '@apply border-r-0': {},
      },
      '& .btn-group-item, & .ui-btn--group-item': {
        '@apply rounded-none': {},
      },
    },
    /** Hook for aqua theme map (`ui-btn--group-item`); stacked primitives supply visuals; segment CSS only in `.btn-group-forced`. */
    '.btn-aqua-group-item': {
      '@apply shrink-0': {},
    },
    '.btn-aqua-toggle': {
      '&.active': {
        '@apply btn-aqua-red': {},
      },
      '&:not(.active)': {
        '@apply btn-aqua-white': {},
      },
    },
  }
}

/**
 * Footer modal `.toggle-switch` / `.toggle-switch-thumb` under aqua theme
 * (`html[data-button-theme="aqua"]`). Keys are bare class names for `selectorFor`.
 */
export function buildAquaToggleSwitchThemeRules() {
  return {
    'toggle-switch': {
      '--aqua-hue': '215',
      boxShadow: aquaToggleOffShadow,
      '&[aria-pressed="true"]': {
        '@apply bg-sky-400': {},
        '--aqua-hue': '199',
        boxShadow:
          '0 0.25em 0.4em rgba(0, 0, 0, 0.28),' +
          '0 0.08em 0.12em hsla(var(--aqua-hue), 100%, 36.7%, 0.45),' +
          'inset 0 0.2em 0.4em hsla(calc(var(--aqua-hue) + 4), 100%, 9.6%, 0.55),' +
          'inset 0 0.3em 0.4em 0.1em hsla(var(--aqua-hue), 100%, 36.7%, 0.55)',
      },
      '&[aria-pressed="false"]': {
        '@apply bg-gray-300': {},
        boxShadow: aquaToggleOffShadow,
      },
    },
    'toggle-switch-thumb': {
      boxShadow:
        '0 0.12em 0.25em rgba(0, 0, 0, 0.35), 0 0 0.05em rgba(0, 0, 0, 0.2), inset 0 0.1em 0.15em rgba(255, 255, 255, 0.85)',
    },
  }
}

const aquaBlueSurface = {
  background: 'linear-gradient(#b6d2ed, #8ebbe8 35%, #63a1df 36%, #b9edff)',
  borderColor: '#5397e7 #5397e7 #70acf3',
  boxShadow: '0 2px 3px #0003, inset 0 4px 3px -2px #fffd, inset 0 0 3px #164c88aa',
}

const aquaRaisedSurface = {
  color: '#000',
  background: 'linear-gradient(#f5f5f5 40%, #fff 75%)',
  borderColor: '#bbb #aaa #848484',
  boxShadow: '0 2px 3px #0003, inset 0 6px 3px -2px white, inset 0 0 3px #0003',
  '&:hover': { borderColor: '#6984a0' },
}
const aquaSilverSurface = { ...aquaRaisedSurface, background: 'linear-gradient(#d0d0d0 40%, #fff)' }
/** Cheetah GTK notebook surfaces and linked buttons for route selectors. */
export function buildAquaChoiceThemeRules() {
  return {
    'ui-btn--fab': {
      '@apply btn-aqua-silver !h-12 !w-12 !text-lg': {},
    },
    'fab-elevation-shell': {
      boxShadow: '0 4px 10px #0f172a33',
      '&:hover': { boxShadow: '0 6px 14px #0f172a40' },
    },
    'ui-tab-bar': {
      gap: '3px',
      background: '#f5f5f5',
      borderColor: '#bbb #aaa #848484',
      borderRadius: '9px',
      boxShadow: 'inset 0 1px white, 0 1px 3px #0003',
    },
    'ui-tab-button': {
      ...aquaSilverSurface,
      borderRadius: '6px',
      '&.ui-tab-button--active, &:has(> .ui-tab-button-link:active)': aquaBlueSurface,
    },
    'ui-tab-count': {
      background: 'transparent',
      color: '#14365a',
      '&.skeleton-pulse': { background: '#23466a33' },
    },
    'ui-tab-button-menu': {
      borderColor: '#0004',
      '&:hover, &[aria-expanded="true"]': { background: '#21589d26' },
    },
  }
}

const aquaMenuHighlight = {
  background: 'linear-gradient(#3475c6, #205eb8 52%, #174eaa)',
  color: 'white',
  textShadow: '0 1px 1px #123769',
}

/** Cheetah's 5px menu stripes under an AquaOS-style translucent popover. */
export function buildAquaDropdownThemeRules() {
  const panel = {
    borderColor: '#8b94a0',
    boxShadow: 'inset 0 1px white, 0 2px 4px #0002, 0 9px 18px #14233b40',
    backgroundColor: 'rgb(255 255 255 / 94%)',
    backgroundImage: 'linear-gradient(transparent 35%, #61758c1a 40% 64%, transparent 85%)',
    backgroundSize: '100% 5px',
    backdropFilter: 'blur(12px)',
    borderRadius: '4px 4px 8px 8px',
  }
  return {
    'app-nav-drawer': {
      ...panel,
      borderWidth: '1px',
      borderRadius: '0 0 8px 8px',
      paddingBlock: '4px 0',
      '& .nav-menu-grid': { gap: '0', paddingInline: '0' },
      '& .mobile-nav-row': {
        borderRadius: '0',
        paddingInline: 'clamp(0.5rem, 3vw, 1.25rem)',
        fontSize: '0.875rem',
        fontWeight: '500',
        gap: '0.5rem',
        '& svg': { width: '1rem', height: '1rem' },
        '&:active': aquaMenuHighlight,
        '&:focus-visible': { outline: '1px solid #082f77', outlineOffset: '-2px' },
      },
      '& .mobile-nav-divider': {
        margin: '4px 8px',
        borderColor: '#bac1ca',
        boxShadow: '0 1px white',
      },
      '& .mobile-nav-settings': {
        marginTop: '4px',
        paddingBlock: '0.625rem',
        borderTop: '1px solid #aeb5bf',
        background: 'linear-gradient(#f9fafb, #e2e5e9)',
        boxShadow: 'inset 0 1px white',
      },
    },
    'dropdown-menu-panel': {
      ...panel,
      paddingInline: '0',
      '& [role="menuitemradio"]:enabled:is(:hover, :focus-visible)': aquaMenuHighlight,
    },
    'dropdown-menu-item': {
      '&[aria-pressed="true"]': { backgroundColor: '#cde4ff' },
      '&:enabled:is(:hover, :focus-visible, :active)': aquaMenuHighlight,
      '&:focus-visible': { outline: '1px solid #082f77', outlineOffset: '-1px' },
      '&:disabled': { color: '#707070', background: 'transparent' },
    },
    'dropdown-menu-separator': {
      borderColor: '#b5bcc6',
      boxShadow: '0 1px white',
    },
    'dropdown-floating-panel': {
      ...panel,
      '& [role="option"][aria-selected="true"] > label': { backgroundColor: '#deedff' },
      '& label:has(> input:enabled):is(:hover, :focus-within)': {
        background: 'linear-gradient(#deefff, #b6d7ff)',
      },
    },
    'dropdown-trigger[aria-expanded="true"]': {
      borderColor: '#3675bc',
      background: 'linear-gradient(#c9e2ff, #f8fcff)',
    },
  }
}

/** Cheetah window and study controls, with AquaOS Finder and QuickTime finishes. */
export function buildAquaWidgetThemeRules() {
  const metal = 'linear-gradient(#fff, #edf0f4 48%, #d2d7de 51%, #f5f6f7)'
  const sidebar = {
    background: 'repeating-linear-gradient(#edf4fc 0 2px, #e1ebf7 2px 4px)',
    borderColor: '#98aac1',
    boxShadow: 'inset 0 1px white, 0 4px 12px #20304730',
  }
  const frame = {
    background: '#fafbfc',
    border: '1px solid #87909a',
    borderRadius: '9px',
    boxShadow: '0 12px 35px #0f172a55, 0 2px 6px #0003, inset 0 1px white',
  }
  const title = {
    background: metal,
    borderBottom: '1px solid #99a2ad',
    color: '#202733',
    textShadow: '0 1px white',
    boxShadow: 'inset 0 1px white, 0 1px white',
  }
  const segments = {
    '& > button': {
      background: metal,
      color: '#202935',
      border: '1px solid #939da9',
      borderRadius: '0',
      boxShadow: 'inset 0 1px white, 0 1px 2px #0002',
      '&::before, &::after': { display: 'none' },
      '&:first-child': { borderRadius: '5px 0 0 5px' },
      '&:last-child': { borderRadius: '0 5px 5px 0' },
      '& + button': { marginInlineStart: '-1px' },
      '&:hover': { borderColor: '#3978bd', zIndex: '1' },
      '&:is([aria-selected="true"], [aria-pressed="true"], :active)': {
        color: '#09264c',
        background: 'linear-gradient(#a8d1ff, #74adeb 48%, #67a4e6 51%, #c1eeff)',
        borderColor: '#5397e7',
        boxShadow: 'inset 0 1px 3px #22558b66',
        zIndex: '1',
      },
      '&:focus-visible': { outline: '2px solid #184f98', outlineOffset: '-2px', zIndex: '2' },
    },
  }
  return {
    'search-form': {
      '& input[data-live-search]': {
        borderColor: '#9daab8',
        boxShadow: 'inset 0 2px 4px #10274630, 0 1px white',
        '&:focus': {
          borderColor: '#3674bd',
          boxShadow: 'inset 0 1px 3px #19345633, 0 0 0 3px #72baff80',
        },
        '&::placeholder': { color: '#64748b' },
      },
      '& .input-field-leading-icon': { color: '#47617c' },
    },
    'nav-dropdown-sheet': sidebar,
    'mobile-nav-row': {
      paddingInline: '0.5rem',
      color: '#15263b',
      transition: 'none',
      '&:is(:hover, :focus-visible, .nav-link-active)': aquaMenuHighlight,
    },
    'ui-window': {
      ...frame,
      '--window-pad': '1rem',
      padding: 'var(--window-pad)',
      '& > form': { padding: 0 },
      '& .ui-window-title': {
        '@apply not-sr-only': {},
        ...title,
        margin: 'calc(-1 * var(--window-pad)) calc(-1 * var(--window-pad)) 0.875rem',
        padding: '0.5rem var(--window-pad)',
        borderRadius: '8px 8px 0 0',
        fontWeight: '600',
        textAlign: 'center',
      },
    },
    'auth-window.ui-window': {
      '--window-pad': 'clamp(1rem, 5vw, 2rem)',
      background: 'repeating-linear-gradient(#fbfcfe 0 2px, #f1f4f8 2px 4px)',
      '& .ui-window-title': {
        alignSelf: 'stretch',
        marginBottom: 'var(--window-pad)',
        fontSize: '1.125rem',
        lineHeight: '1.5',
        background: `repeating-linear-gradient(90deg, #fff2 0 1px, transparent 1px 3px), ${metal}`,
      },
      '& label': { color: '#202936', textShadow: '0 1px white' },
      '& .input-field': {
        borderRadius: '4px',
        borderColor: '#8b94a0 #aeb6bf #c1c8ce',
        boxShadow: 'inset 0 2px 3px #16263730, 0 1px white',
        color: '#121a25',
        '&::placeholder': { color: '#657184' },
        '&:focus': {
          zIndex: 'auto',
          borderColor: '#3674bd',
          boxShadow: 'inset 0 2px 3px #16263726, 0 0 0 3px #66a5f080',
        },
        '&:user-invalid': { borderColor: '#b42318' },
      },
      '& :is(.input-field-trailing-icon, .input-field-password-toggle)': {
        color: '#52657b',
      },
      '& :is(button, a):focus-visible': { outline: '2px solid #185bb0', outlineOffset: '2px' },
      '& :is(button[type="submit"], .auth-social-stack button)': {
        // Keep Button's large minimum height, but allow long provider labels to wrap.
        height: 'auto !important',
        paddingBlock: '0.375rem',
        background: metal,
        color: '#162338',
        border: '1px solid #939da9',
        boxShadow: 'inset 0 1px white, 0 2px 3px #10274630',
        textShadow: '0 1px #ffffff90',
        '&::before, &::after': { display: 'none' },
        '&:enabled:active': { boxShadow: 'inset 0 2px 4px #16356266' },
        '& .ui-button-content': {
          whiteSpace: 'normal',
          textAlign: 'center',
          textShadow: 'inherit',
        },
      },
      '& button[type="submit"]': {
        ...aquaBlueSurface,
        fontWeight: '600',
      },
      '& .auth-social-divider-line': { background: '#acb4bf', boxShadow: '0 1px white' },
      '& a': { color: '#154e9e' },
    },
    'flashcard-progress': {
      height: '0.75rem',
      width: 'clamp(4rem, 11vw, 6rem)',
      boxShadow: 'inset 0 1px 2px #24364e40, inset 0 0 0 1px #24364e20',
      '& > div': {
        // Overlay the status color so learning, review and graduation stay distinct.
        backgroundImage: 'linear-gradient(#fff7, #fff2 45%, transparent 52%, #fff3)',
        boxShadow: 'inset 0 0 0 1px #0002',
      },
    },
    'audio-player-btn': {
      ...aquaSilverSurface,
      borderWidth: '1px',
      '&::before, &::after': { display: 'none' },
      '&:not(:disabled):is([aria-pressed="true"], :active)': aquaBlueSurface,
      '&:focus-visible': { outline: '2px solid #3674bd', outlineOffset: '2px' },
    },
    'audio-preview': {
      borderRadius: '8px',
      background: metal,
      border: '1px solid #8a9099',
      '&::-webkit-media-controls-panel': { background: metal },
    },
    'ui-view-selector': segments,
  }
}
