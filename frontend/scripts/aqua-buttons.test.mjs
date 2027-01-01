import assert from 'node:assert/strict'
import test from 'node:test'
import postcss from 'postcss'
import tailwindcss from 'tailwindcss'
import config from '../tailwind.config.js'

test('Aqua study and navigation buttons share the silver toolbar and blue pressed surfaces', async () => {
  const roles = [
    'toolbar',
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
        if (state.includes(':active') && decl.prop === 'background') styles.pressed = decl.value
        if (state === ':focus-visible' && decl.prop === 'outline-style') styles.focus = decl.value
      })
    })
    assert.match(styles.background, /#d0d0d0/, role)
    assert.match(styles.pressed, /#63a1df/, role)
    assert.equal(styles.focus, 'solid', role)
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
