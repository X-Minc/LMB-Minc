// Usage: node tools/perf-v9.cjs path/to/play.log.err
'use strict'
const fs = require('node:fs')
const readline = require('node:readline')
const { stripVTControlCharacters } = require('node:util')

function parse(line) {
    const text = stripVTControlCharacters(line)
    const tag = /\bV9 (perf|queues|dlss5) /.exec(text)
    if (!tag) return
    const timestamp = text.match(/\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z/)?.[0] || ''
    const fields = { timestamp }
    const pairs = text.slice(tag.index + tag[0].length).matchAll(/\b([a-z][a-z0-9_]*)=(-?\d+(?:\.\d+)?|true|false|0x[a-f0-9]+|\d+x\d+|none|present|upscale|NGX(?:_FP8)?|openNR_FP16)(?=\s|$)/g)
    for (const [, key, value] of pairs) fields[key] = value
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

async function exportLog(file) {
    if (!file) throw Error('Usage: node tools/perf-v9.cjs path/to/play.log.err')
    const rows = { perf: [], queues: [], dlss5: [] }
    const input = readline.createInterface({ input: fs.createReadStream(file), crlfDelay: Infinity })
    for await (const line of input) {
        const row = parse(line)
        if (row) rows[row.kind].push(row.fields)
    }
    if (!Object.values(rows).some(group => group.length)) throw Error('No V9 performance samples. Check Tools > Performance diagnostics and the session log.')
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
    exportLog(process.argv[2]).catch(err => { console.error(err.message); process.exitCode = 1 })
}
module.exports = { parse }
