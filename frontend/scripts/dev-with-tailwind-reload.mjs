#!/usr/bin/env node
/**
 * Vite wrapper: when Tailwind/PostCSS/Vite config (or `tailwind.*.mjs` brand
 * layers) change, kill and respawn Vite in a fresh Node process so ESM-cached
 * `addComponents` exports are not stale. Plain `vite` HMR cannot clear that cache.
 */
import { spawn } from 'node:child_process'
import { watchFile } from 'node:fs'
import { createRequire } from 'node:module'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { configChanged } from './config-changes.mjs'

const frontendRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const require = createRequire(import.meta.url)
const viteBin = path.resolve(
  path.dirname(require.resolve('vite/package.json')),
  require('vite/package.json').bin.vite
)
const PORT = Number(process.env.PORT || 5173)

const watchFiles = [
  'vite.config.ts',
  'vite.config.js',
  'tailwind.config.js',
  'tailwind.config.ts',
  'postcss.config.cjs',
  'postcss.config.js',
  'tailwind.lingo.mjs',
  'tailwind.aqua-buttons.mjs',
  'tailwind.flat-buttons.mjs',
].map((f) => path.join(frontendRoot, f))

let child = null
let restartTimer = null
let shuttingDown = false

function killChild() {
  return new Promise((resolve) => {
    const prev = child
    child = null
    if (!prev) {
      resolve()
      return
    }
    let settled = false
    const done = () => {
      if (settled) return
      settled = true
      resolve()
    }
    prev.once('exit', done)
    try {
      prev.kill('SIGTERM')
    } catch {
      done()
      return
    }
    setTimeout(() => {
      try {
        if (!settled && prev.exitCode === null && prev.signalCode === null) prev.kill('SIGKILL')
      } catch {
        /* already gone */
      }
      setTimeout(done, 200)
    }, 1200)
  })
}

function start() {
  // Own the listener directly. Stopping a pnpm intermediary can leave Vite serving stale CSS.
  if (shuttingDown) return
  const server = spawn(
    process.execPath,
    [viteBin, '--host', '--strictPort', '--port', String(PORT), ...process.argv.slice(2)],
    { cwd: frontendRoot, stdio: 'inherit' }
  )
  child = server
  server.on('exit', (code) => {
    if (child !== server) return
    child = null
    if (code) process.exitCode = code
  })
}

let restarting = false
function scheduleRestart(reason) {
  if (shuttingDown) return
  if (restarting) return
  clearTimeout(restartTimer)
  restartTimer = setTimeout(() => {
    void (async () => {
      console.log(`\n  ➜  ${reason}; restarting Vite (clears Tailwind ESM cache)…\n`)
      restarting = true
      await killChild()
      restarting = false
      start()
    })()
  }, 200)
}

for (const file of watchFiles) {
  const changed = configChanged(file)
  // Poll by path so atomic replacements and newly created configs stay watched.
  watchFile(file, { interval: 250 }, () => {
    if (changed()) scheduleRestart(`config changed (${path.basename(file)})`)
  })
}

function shutdown() {
  if (shuttingDown) return
  shuttingDown = true
  clearTimeout(restartTimer)
  void killChild().then(() => process.exit(0))
}

process.on('SIGINT', shutdown)
process.on('SIGTERM', shutdown)

start()
