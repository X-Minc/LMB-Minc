// Usage: node tools/perf-v9.cjs path/to/play.log.err
'use strict'
const fs = require('node:fs')
const readline = require('node:readline')
const { stripVTControlCharacters } = require('node:util')

function parse(line) {
    const text = stripVTControlCharacters(line)
    const tag = /\bV9 (perf|queues|dlss5|rr|rrgpu|drive|slab|xefg|memory) /.exec(text)
    if (!tag) return
    const timestamp = text.match(/\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z/)?.[0] || ''
    const fields = { timestamp }
    const pairs = text.slice(tag.index + tag[0].length).matchAll(/\b([a-z][a-z0-9_]*)=(-?\d+(?:\.\d+)?|true|false|0x[a-f0-9]+|\d+x\d+|none|present|upscale|NGX(?:_FP8)?|openNR_FP16)(?=\s|$)/g)
    for (const [, key, value] of pairs) fields[key] = value
    if (['drive', 'slab', 'xefg', 'memory'].includes(tag[1])) {
        const last = { drive: 'dropped', slab: 'trim_bytes', xefg: 'result', memory: 'headroom_mib' }
        if (!fields[last[tag[1]]]) return
        return { kind: tag[1], fields }
    }
    if (tag[1] === 'rr' || tag[1] === 'rrgpu') {
        if (tag[1] === 'rr' ? !fields.water_hits : !fields.ngx_n) return
        if (tag[1] === 'rr') {
            fields.raw_percent = Number(fields.verdicts) ? (Number(fields.raw_bp) / 100).toFixed(2) : ''
        } else {
            for (const stage of ['decode', 'distance', 'water', 'glass', 'ngx']) {
                if (fields[stage + '_n'] === '0') fields[stage + '_ms'] = ''
            }
        }
        return { kind: tag[1], fields }
    }
    if (tag[1] === 'dlss5') {
        if (!fields.seq || !fields.cpu_record_us_max) return
        return { kind: 'dlss5', fields }
    }
    const perf = tag[1] === 'perf'
    if (!(Number(fields.frames) > 0) || !(perf ? fields.worst_fg_code : fields.dlss5_gpu_ms_per_call)) return
    if (perf) {
        const { used_mib: used, budget_mib: budget, frames } = fields
        fields.headroom_mib = used >= 0 && budget >= 0 ? budget - used : ''
        for (const key of ['rt_updates', 'rt_builds', 'tex_made', 'pso_wait_us']) {
            fields[key + '_avg'] = fields.delta_valid === 'true' ? (Number(fields[key]) / frames).toFixed(3) : ''
        }
    } else {
        // No timestamp results in the window does not imply a zero-cost queue.
        if (fields.dlss5_samples === '0') fields.dlss5_gpu_ms_per_call = ''
        if (fields.graphics_kinds === '0') fields.graphics_ms_avg = ''
        if (fields.compute_kinds === '0') fields.compute_ms_avg = ''
    }
    return { kind: tag[1], fields }
}

// Use individual complete frame intervals. Never average window percentiles.
function drivingSummary(frames, first = 1, last = Infinity) {
    const rows = frames.filter(r => +r.frame >= first && +r.frame <= last && +r.gap_us > 0)
    if (!rows.length) return []
    const gaps = rows.map(r => +r.gap_us).sort((a, b) => a - b)
    const quantile = q => gaps[Math.ceil(gaps.length * q) - 1]
    let slow = 0, streak = 0, maxStreak = 0, missed = 0, total = 0
    let left = 0, windowUs = 0, worst = Infinity
    for (const [i, r] of rows.entries()) {
        const gap = +r.gap_us
        if (i && +rows[i - 1].frame + 1 !== +r.frame) {
            missed += Math.max(0, +r.frame - +rows[i - 1].frame - 1)
            streak = 0
            windowUs = 0
            left = i
        }
        total += gap
        windowUs += gap
        while (left < i && windowUs - +rows[left].gap_us >= 5000000) windowUs -= +rows[left++].gap_us
        if (windowUs >= 5000000) worst = Math.min(worst, 1e6 * (i - left + 1) / windowUs)
        if (gap >= 50000) slow++
        streak = gap > +r.budget_us ? streak + 1 : 0
        maxStreak = Math.max(maxStreak, streak)
    }
    return [{
        first: rows[0].frame, last: rows.at(-1).frame, samples: rows.length, missing: missed,
        fps: (1e6 * rows.length / total).toFixed(3), worst_5s_fps: Number.isFinite(worst) ? worst.toFixed(3) : '',
        p95_us: quantile(.95), p99_us: quantile(.99), max_us: gaps.at(-1), ge50ms: slow,
        ge50ms_per_1000: (slow * 1000 / rows.length).toFixed(2), longest_over_budget: maxStreak
    }]
}

async function exportLog(file, first = 1, last = Infinity) {
    if (!Number.isInteger(first) || first < 1 || (last !== Infinity && !Number.isInteger(last)) || last < first)
        throw Error('Expected first and last frame numbers in ascending order.')
    if (!file) throw Error('Usage: node tools/perf-v9.cjs path/to/play.log.err')
    const rows = { perf: [], queues: [], dlss5: [], rr: [], rrgpu: [], drive: [], slab: [], xefg: [], memory: [] }
    const input = readline.createInterface({ input: fs.createReadStream(file), crlfDelay: Infinity })
    for await (const line of input) {
        const row = parse(line)
        if (row) rows[row.kind].push(row.fields)
    }
    if (!Object.values(rows).some(group => group.length)) throw Error('No V9 performance samples. Check Tools > Performance diagnostics and the session log.')
    // Preserve the full timeline for P99. Merge overlapping pre/post windows by frame id.
    const triggers = rows.drive.filter(r => r.trigger === 'true').map(r => +r.frame)
    let next = 0
    rows.hitches = rows.drive.filter(r => {
        while (next < triggers.length && triggers[next] < +r.frame - 30) next++
        return next < triggers.length && triggers[next] <= +r.frame + 60
    })
    rows.summary = drivingSummary(rows.drive, first, last)
    for (const [kind, records] of Object.entries(rows)) {
        if (!records.length) continue
        const keys = Object.keys(records[0])
        const output = file + '.' + kind + '.csv'
        const csv = [keys.join(','), ...records.map(row => keys.map(k => row[k] ?? '').join(','))]
        fs.writeFileSync(output, csv.join('\r\n') + '\r\n', { flag: 'wx' })
        console.log(output, records.length, 'windows')
    }
}
if (require.main === module) {
    exportLog(process.argv[2], ...process.argv.slice(3, 5).map(Number)).catch(err => { console.error(err.message); process.exitCode = 1 })
}
module.exports = { parse, drivingSummary }
