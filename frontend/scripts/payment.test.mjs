import assert from 'node:assert/strict'
import test from 'node:test'
import { topUpCents } from '../src/utils/payment.ts'

test('top ups convert decimal input to exact USD cents', () => {
  for (const [value, cents] of [
    ['1', 100],
    ['1.9', 190],
    ['1.99', 199],
    ['2.01', 201],
    ['19.90', 1990],
    ['10.29', 1029],
  ]) {
    assert.equal(topUpCents(value), cents)
  }
})
test('top ups reject invalid or unsafe amounts before checkout', () => {
  for (const value of [
    '',
    '0',
    '0.99',
    '-1',
    '1.999',
    '1e3',
    'NaN',
    'Infinity',
    '90071992547409.92',
  ]) {
    assert.equal(topUpCents(value), null)
  }
})
