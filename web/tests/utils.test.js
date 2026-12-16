import { describe, it, expect } from 'vitest'
import { compareVersions, formatBytes, secondsToString } from '../src/utils/format.js'

describe('formatBytes', () => {
  it('renders n/a for empty values and base-1000 units otherwise', () => {
    expect(formatBytes(0)).toBe('n/a')
    expect(formatBytes(null)).toBe('n/a')
    expect(formatBytes(1000)).toBe('1 KB')
    expect(formatBytes(1500)).toBe('1.5 KB')
    expect(formatBytes(1500000)).toBe('1.5 MB')
    expect(formatBytes(123)).toBe('123 Bytes')
  })
})

describe('compareVersions', () => {
  it('compares numeric dotted versions', () => {
    expect(compareVersions('2.10.5', '3.0.0')).toBe(-1)
    expect(compareVersions('3.0.0', '3.0.0')).toBe(0)
    expect(compareVersions('3.1.0', '3.0.0')).toBe(1)
    expect(compareVersions('3.0', '3.0.0')).toBe(0)
  })
})

describe('secondsToString', () => {
  it('formats remaining time like the old helper', () => {
    expect(secondsToString(0)).toBe('')
    expect(secondsToString(65)).toBe('1m 5s ')
    expect(secondsToString(3725)).toBe('1h 2m 5s ')
    expect(secondsToString(90061)).toBe('1d 1h 1m 1s ')
  })
})
