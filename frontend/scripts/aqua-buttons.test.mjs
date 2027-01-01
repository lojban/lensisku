import assert from 'node:assert/strict'
import test from 'node:test'
import postcss from 'postcss'
import tailwindcss from 'tailwindcss'
import config from '../tailwind.config.js'

test('Aqua study and navigation buttons share silver and blue pressed surfaces', async () => {
  const roles = [
    'sort-sky',
    'sort-blue',
    'sort-amber',
    'sort-emerald',
    'aqua-default',
    'neutral',
    'neutral-muted',
    'neutral-slate',
    'empty',
    'cancel',
    'dismiss',
    'read',
    'get',
    'continue',
    'back',
    'previous',
    'forward',
    'next',
  ]
  const raw = roles.map((role) => 'ui-btn--' + role).join(' ')
  const plugin = tailwindcss({ ...config, content: [{ raw }], safelist: [] })
  const { root } = await postcss([plugin]).process('@tailwind components;', { from: undefined })
  for (const role of roles) {
    const selector = 'html[data-button-theme="aqua"] .ui-btn--' + role
    const styles = {}
    root.walkRules((rule) => {
      if (!rule.selector.startsWith(selector)) return
      const state = rule.selector.slice(selector.length)
      if (state && !state.startsWith(':')) return
      rule.walkDecls((decl) => {
        if (!state) styles[decl.prop] = decl.value
        if (state.includes(':active') && decl.prop === 'background-color')
          styles.pressed = decl.value
        if (state === ':focus-visible' && decl.prop === 'outline-style') styles.focus = decl.value
      })
    })
    assert.match(styles['background-color'], /#d0d0d0/, role)
    assert.match(styles.pressed, /#63a1df/, role)
    assert.equal(styles.focus, 'solid', role)
  }
})

test('Aqua toolbar controls use the flatter silver surface without curved gloss at joins', async () => {
  const plugin = tailwindcss({ ...config, content: [{ raw: 'ui-btn--toolbar' }], safelist: [] })
  const { root } = await postcss([plugin]).process('@tailwind components;', { from: undefined })
  const selector = 'html[data-button-theme="aqua"] .ui-btn--toolbar'
  const surfaces = []
  root.walkRules((rule) => {
    if (!rule.selector.startsWith(selector)) return
    assert.doesNotMatch(rule.selector, /::?(before|after)/)
    rule.walkDecls('background', (decl) => surfaces.push(decl.value))
  })
  assert.ok(surfaces.some((value) => value.includes('#d0d0d0')))
  assert.ok(surfaces.some((value) => value.includes('#63a1df')))
})

test('card toolbar actions stay 24px high and Play shares their Aqua surfaces', async () => {
  const raw = 'ui-btn--toolbar audio-player-btn'
  const plugin = tailwindcss({ ...config, content: [{ raw }], safelist: [] })
  const { root } = await postcss([plugin]).process('@tailwind components;', { from: undefined })
  const surfaces = (name) => {
    const selector = 'html[data-button-theme="aqua"] .' + name
    const styles = {}
    root.walkRules((rule) => {
      if (rule.selector === selector) {
        rule.walkDecls('background', (decl) => (styles.normal = decl.value))
      }
      if (rule.selector.startsWith(selector) && rule.selector.includes('aria-pressed')) {
        rule.walkDecls('background', (decl) => (styles.pressed = decl.value))
      }
    })
    return styles
  }
  const toolbar = surfaces('ui-btn--toolbar')
  assert.match(toolbar.pressed, /#63a1df/)
  assert.deepEqual(surfaces('audio-player-btn'), toolbar)
  for (const selector of ['html[data-button-theme="aqua"] .ui-btn--toolbar', '.audio-player-btn']) {
    const heights = []
    root.walkRules(selector, (rule) => rule.walkDecls('height', (decl) => heights.push(decl.value)))
    assert.ok(heights.includes('1.5rem'), selector)
  }
})

test('joined Aqua controls keep the surface of each button', async () => {
  const raw = 'btn-group-forced ui-btn--group-item ui-btn--toolbar ui-btn--empty'
  const plugin = tailwindcss({ ...config, content: [{ raw }], safelist: [] })
  const { root } = await postcss([plugin]).process('@tailwind components;', { from: undefined })
  const properties = new Set()
  root.walkRules((rule) => {
    if (!rule.selector.startsWith('html[data-button-theme="aqua"] .btn-group-forced')) return
    if (!rule.selector.includes('.ui-btn--group-item')) return
    rule.walkDecls((decl) => properties.add(decl.prop))
  })
  assert.ok(properties.has('border-radius'))
  assert.ok(properties.has('border-inline-end-width'))
  assert.ok(!properties.has('box-shadow'))
  assert.ok(!properties.has('background'))
})

test('floating Create keeps a pink toolbar surface when its menu opens', async () => {
  const raw = 'ui-btn--toolbar-pink'
  const plugin = tailwindcss({ ...config, content: [{ raw }], safelist: [] })
  const { root } = await postcss([plugin]).process('@tailwind components;', { from: undefined })
  const selector = 'html[data-button-theme="aqua"] .ui-btn--toolbar-pink'
  const backgrounds = {}
  root.walkRules((rule) => {
    if (!rule.selector.startsWith(selector)) return
    assert.doesNotMatch(rule.selector, /::?(before|after)/)
    rule.walkDecls('background', (decl) => {
      if (rule.selector === selector) backgrounds.closed = decl.value
      if (rule.selector.includes('aria-expanded')) backgrounds.open = decl.value
    })
  })
  assert.match(backgrounds.closed, /#db2777/)
  assert.match(backgrounds.open, /#db2777/)
  assert.notEqual(backgrounds.open, backgrounds.closed)
})

test('Convex Aqua actions share the same gloss and shadow geometry', async () => {
  const roles = ['neutral-slate', 'toggle', 'read', 'create', 'history', 'edit']
  const raw = roles.map((role) => 'ui-btn--' + role).join(' ')
  const plugin = tailwindcss({ ...config, content: [{ raw }], safelist: [] })
  const { root } = await postcss([plugin]).process('@tailwind components;', { from: undefined })
  const finishes = roles.map((role) => {
    const selector =
      'html[data-button-theme="aqua"] .ui-btn--' + role + (role === 'toggle' ? ':not(.active)' : '')
    const finish = {}
    root.walkRules((rule) => {
      if (rule.selectors.includes(selector)) {
        rule.walkDecls('box-shadow', (decl) => {
          finish.shadow = decl.value
        })
      }
      for (const layer of ['before', 'after']) {
        if (!rule.selectors.includes(selector + '::' + layer)) continue
        rule.walkDecls((decl) => {
          if (['background', 'border-radius', 'inset-inline'].includes(decl.prop))
            finish[layer + decl.prop] = decl.value
        })
      }
    })
    return finish
  })
  assert.match(finishes[0].shadow, /inset .*var\(--aqua-hue/)
  for (const layer of ['before', 'after']) {
    assert.match(finishes[0][layer + 'background'], /linear-gradient/)
    assert.ok(finishes[0][layer + 'border-radius'])
  }
  finishes.forEach((finish, i) => assert.deepEqual(finish, finishes[0], roles[i]))
})

test('Aqua mobile navigation has a visible pinstriped frame with the dropdown shadow', async () => {
  const raw = 'app-nav-drawer dropdown-menu-panel'
  const plugin = tailwindcss({ ...config, content: [{ raw }], safelist: [] })
  const { root } = await postcss([plugin]).process('@tailwind components;', { from: undefined })
  function styles(name) {
    const declarations = {}
    root.walkRules('html[data-button-theme="aqua"] .' + name, (rule) => {
      rule.walkDecls((decl) => (declarations[decl.prop] = decl.value))
    })
    return declarations
  }
  const drawer = styles('app-nav-drawer')
  const panel = styles('dropdown-menu-panel')
  assert.equal(drawer['border-width'], '1px')
  assert.equal(drawer['border-radius'], '0 0 8px 8px')
  assert.equal(drawer['background-size'], '100% 5px')
  for (const prop of ['background-color', 'background-image', 'backdrop-filter']) {
    assert.ok(drawer[prop])
    assert.equal(drawer[prop], panel[prop])
  }
  assert.match(drawer['box-shadow'], /inset/)
  assert.equal(drawer['box-shadow'], panel['box-shadow'])
  assert.equal(drawer['border-color'], panel['border-color'])
})
