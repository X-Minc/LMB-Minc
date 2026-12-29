'use strict'
const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const os = require('node:os')
const { execFileSync } = require('node:child_process')
const { parse, drivingSummary } = require('./perf-v9.cjs')

test('complete driving samples only, including zero counters', () => {
    assert.equal(parse('V9 drive frame=1 gap_us=1'), undefined)
    assert.equal(parse('V9 drive frame=1 gap_us=1 dropped=0').fields.dropped, '0')
    assert.equal(parse('V9 xefg frame=2 shown=1 result=-4').fields.result, '-4')
    assert.equal(parse('V9 memory peak_mib=5201 budget_mib=5201 headroom_mib=0').fields.headroom_mib, '0')
    assert.equal(parse('V9 slab pool=0 requests=1 trim_bytes=0').kind, 'slab')
    assert.equal(parse('V9 rr seq=1 verdicts=10 raw_bp=9000 water_hits=0').fields.raw_percent,'90.00')
})

test('missing frames break consecutive runs and rolling windows', () => {
    const rows = [1,2,4,5].map(frame => ({ frame, budget_us: 30000, gap_us: 50000 }))
    const [summary] = drivingSummary(rows)
    assert.equal(summary.missing, 1)
    assert.equal(summary.longest_over_budget, 2)
    assert.equal(summary.worst_5s_fps, '')
    assert.equal(summary.ge50ms, 4)
    assert.equal(drivingSummary(rows, 2, 4)[0].samples, 2)
})

test('export includes 60 frames before, 30 after and merges overlap', t => {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'minc-drive-'))
    const file = path.join(dir, 'play.log.err')
    t.after(() => {
        for (const name of fs.readdirSync(dir)) fs.unlinkSync(path.join(dir, name))
        fs.rmdirSync(dir)
    })
    fs.writeFileSync(file, Array.from({length:220}, (_, n) =>
        'V9 drive frame=' + (n+1) + ' gap_us=33333 budget_us=33333 trigger=' +
        (n === 69 || n === 72) + ' dropped=0').join('\n'))
    execFileSync(process.execPath, [require.resolve('./perf-v9.cjs'), file, '20', '210'])
    const csv = suffix => fs.readFileSync(file + '.' + suffix + '.csv', 'utf8').trim().split(/\r?\n/)
    const selected = csv('hitches')
    assert.equal(selected.length, 95)
    assert.equal(selected[1].split(',')[1], '10')
    assert.equal(selected.at(-1).split(',')[1], '103')
    assert.match(csv('summary')[1], /^20,210,191,0,30.000,30.000,/)
})
