import test from 'node:test'
import assert from 'node:assert/strict'
import { exportFilename, exportFormat, exportExtension } from '../src/utils/exportFormat.ts'

test('export names preserve the server filename without quotes or extra header parameters', () => {
  assert.equal(exportFilename('attachment; filename="pairs_1_2.tsv"', 'pairs.tsv'), 'pairs_1_2.tsv')
  assert.equal(exportFilename('attachment; filename="file.pdf"; size=6', 'export.pdf'), 'file.pdf')
  assert.equal(
    exportFilename(
      "attachment; filename=default.pdf; filename*=UTF-8''%E8%BE%9E%E6%9B%B8.pdf",
      'export.pdf'
    ),
    '辞書.pdf'
  )
})
test('unusable headers keep the fallback and requested file type', () => {
  for (const header of [
    undefined,
    'attachment',
    'inline; filename=""',
    "attachment; filename*=UTF-8''%EE.pdf",
    'attachment; filename="folder/name.pdf"',
    'attachment; filename="file.json"',
  ])
    assert.equal(exportFilename(header, 'default.pdf'), 'default.pdf')
})
test('export query formats match the server file extensions', () => {
  assert.deepEqual(
    ['pdf', 'latex', 'xml', 'json', 'tsv'].map((x) => exportExtension(exportFormat(x))),
    ['pdf', 'tex', 'xml', 'json', 'zip']
  )
  assert.equal(exportFormat('tex'), 'latex')
  assert.equal(exportFormat('unknown'), 'pdf')
  assert.equal(exportFormat(''), 'pdf')
})
