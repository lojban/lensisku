import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import { once } from 'node:events'
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { createInterface } from 'node:readline'
import test from 'node:test'

test('theme edits restart the Vite process itself', { timeout: 10000 }, async (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'theme-restart-'))
  const scripts = join(dir, 'scripts')
  const vite = join(dir, 'node_modules/vite')
  mkdirSync(scripts)
  mkdirSync(vite, { recursive: true })
  for (const file of ['dev-with-tailwind-reload.mjs', 'config-changes.mjs']) {
    copyFileSync(new URL(file, import.meta.url), join(scripts, file))
  }
  // Stand in for Vite without opening a socket. Report the owner and termination order.
  writeFileSync(join(vite, 'package.json'), JSON.stringify({ bin: { vite: 'stub.cjs' } }))
  writeFileSync(
    join(vite, 'stub.cjs'),
    `
    console.log('ready', process.ppid)
    process.on('SIGTERM', () => { console.log('stopped'); process.exit() })
    setTimeout(() => process.exit(1), 8000)
  `
  )
  const child = spawn(process.execPath, [join(scripts, 'dev-with-tailwind-reload.mjs')], {
    cwd: dir,
    stdio: ['ignore', 'pipe', 'inherit'],
  })
  t.after(() => {
    child.kill()
    rmSync(dir, { recursive: true, force: true })
  })
  const lines = createInterface({ input: child.stdout })
  const events = []
  for await (const line of lines) {
    if (line === 'stopped') events.push(line)
    if (!line.startsWith('ready ')) continue
    assert.equal(line, 'ready ' + child.pid)
    events.push('ready')
    if (events.length > 1) break
    writeFileSync(join(dir, 'tailwind.aqua-buttons.mjs'), '// changed')
  }
  assert.deepEqual(events, ['ready', 'stopped', 'ready'])
  const exit = once(child, 'exit')
  child.kill()
  await exit
})
