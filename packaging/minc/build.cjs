// Windows x64 release builder. Node.js 20+, no npm packages.
const fs = require('node:fs')
const path = require('node:path')
const crypto = require('node:crypto')
const { execFileSync: exec } = require('node:child_process')
const manifest = require('./runtime.json')
const root = path.resolve(__dirname, '..', '..')
process.chdir(root)
const { join, resolve, dirname } = path
const options = new Set(process.argv.slice(2))
const env = process.env
const folder = manifest.name
const guides = ['README.md', 'README.zh-CN.md', 'CHANGELOG.md', 'CHANGELOG.zh-CN.md', 'BUILD.md', 'BUILD.zh-CN.md']
const upstreamFolder = path.basename(new URL(manifest.upstream.url).pathname, '.zip')
const cache = resolve('target/minc-runtime')
const local = resolve(env.LMB_RUNTIME_DIR || 'target/runtime-input')
const models = resolve(env.LMB_MODEL_DIR || local)
const offline = options.has('--offline')
const mkdir = p => fs.mkdirSync(p, { recursive: true })
const read = p => fs.readFileSync(p, 'utf8')
const output = (cmd, args, cwd = root) => exec(cmd, args, { cwd, encoding: 'utf8' }).trim()
const run = (cmd, args, opts = {}) => exec(cmd, args, { stdio: 'inherit', ...opts })
const list = dir => fs.readdirSync(dir, { recursive: true })
  .filter(p => fs.statSync(join(dir, p)).isFile()).map(p => p.replaceAll('\\', '/')).sort()
function sha(file) {
  const hash = crypto.createHash('sha256')
  const buf = Buffer.allocUnsafe(1024 * 1024)
  const fd = fs.openSync(file, 'r')
  try {
    for (let n; (n = fs.readSync(fd, buf)) > 0;) hash.update(buf.subarray(0, n))
  } finally { fs.closeSync(fd) }
  return hash.digest('hex')
}
function copy(src, dest) {
  mkdir(dirname(dest))
  fs.copyFileSync(src, dest)
}
function valid(file, expected) {
  if (!fs.existsSync(file)) return false
  if (sha(file) === expected) return true
  console.error('SHA256 mismatch:', file)
  return false
}
function download(url, file) {
  run('curl.exe', ['--proto', '=https', '--proto-redir', '=https', '-fsSL',
    '--retry', '2', '--connect-timeout', '15', '--max-time', '1200', '-o', file, url])
}
// Only stream one allowlisted member. Never unpack downloaded directory trees.
function extract(archive, member, dest) {
  const fd = fs.openSync(dest, 'w')
  try { exec('tar.exe', ['-xOf', archive, member], { stdio: ['ignore', fd, 'inherit'] }) }
  finally { fs.closeSync(fd) }
}
function prepare(work) {
  const sources = new Map()
  const missing = []
  for (const [file, digest] of Object.entries(manifest.files)) {
    const model = file.endsWith('/nvngx_dlssnr.dll')
    const candidate = join(model ? models : local, file)
    const saved = join(cache, file)
    if (valid(candidate, digest)) sources.set(file, candidate)
    else if (!model && valid(saved, digest)) sources.set(file, saved)
    else missing.push(file)
  }
  const accept = (file, tmp) => {
    if (!valid(tmp, manifest.files[file])) throw Error('Bad download: ' + file)
    const saved = join(cache, file)
    mkdir(dirname(saved))
    fs.renameSync(tmp, saved)
    sources.set(file, saved)
  }
  const fetchable = () => missing.filter(f => !sources.has(f) && !f.endsWith('/nvngx_dlssnr.dll'))
  const tmp = join(work, 'component.tmp')
  if (!offline && env.LMB_RUNTIME_URL) {
    const mirror = new URL(env.LMB_RUNTIME_URL.replace(/\/+$/, '') + '/')
    if (mirror.protocol !== 'https:' || mirror.search || mirror.hash || mirror.username || mirror.password)
      throw Error('LMB_RUNTIME_URL must be an HTTPS directory without credentials or query')
    for (const file of fetchable()) {
      download(new URL(file, mirror).href, tmp)
      accept(file, tmp)
    }
  }
  if (!offline && fetchable().length && !options.has('--no-upstream')) {
    const archive = join(work, 'upstream.zip')
    console.log('Fetching pinned upstream runtime bundle (no Minc ZIP required)')
    download(manifest.upstream.url, archive)
    if (!valid(archive, manifest.upstream.sha256)) throw Error('Upstream archive checksum failed')
    const entries = output('tar.exe', ['-tf', archive]).split(/\r?\n/)
    for (const file of fetchable()) {
      const member = entries.find(e => e === file || e === upstreamFolder + '/' + file)
      if (!member) continue
      extract(archive, member, tmp)
      accept(file, tmp)
    }
    fs.unlinkSync(archive)
  }
  const incomplete = missing.filter(f => !sources.has(f))
  if (incomplete.length) {
    for (const f of incomplete) console.error('Required:', join(f.endsWith('/nvngx_dlssnr.dll') ? models : local, f))
    throw Error('Missing or invalid runtime files. No release generated.')
  }
  console.log('Verified', sources.size, 'runtime files')
  return sources
}

function compile(dest) {
  const triple = 'x86_64-pc-windows-msvc'
  const cargo = (pkg, dir, extra, vars) => {
    const cwd = resolve(dir)
    const mode = offline ? '--frozen' : '--locked'
    run('cargo.exe', ['build', mode, '--release', '-p', pkg, '--bin', pkg,
      '--target-dir', join(cwd, 'target'), ...extra], { cwd, env: vars })
  }
  for (const cpu of ['x86-64-v3', 'znver5']) {
    const vars = { ...env, RUSTFLAGS: '-C target-cpu=' + cpu }
    delete vars.CARGO_ENCODED_RUSTFLAGS
    cargo('larp', '.', ['--target', triple], vars)
    copy(join('target', triple, 'release/larp.exe'), join(dest, cpu + '.exe'))
  }
  const vars = { ...env }
  delete vars.RUSTFLAGS
  delete vars.CARGO_ENCODED_RUSTFLAGS
  delete vars.CARGO_BUILD_TARGET
  cargo('larp-launcher', 'launcher', [], vars)
  copy('launcher/target/release/larp-launcher.exe', join(dest, 'larp-launcher.exe'))
}

function assemble(work, sources, binaries, version, commit, launcherCommit = commit, packageCommit = commit) {
  const stage = join(work, folder)
  for (const [file, src] of sources) {
    const target = join(stage, file)
    copy(src, target)
    if (sha(target) !== manifest.files[file]) throw Error('Runtime changed: ' + file)
  }
  const template = join(__dirname, 'template')
  for (const file of list(template)) copy(join(template, file), join(stage, file))
  for (const ini of ['classic', 'default', 'vodka']) {
    const file = 'bin/presets/' + ini + '.ini'
    copy(join('packaging/frontier-launcher', file), join(stage, file))
  }
  copy('tools/perf-v9.cjs', join(stage, 'tools/perf-v9.cjs'))
  copy('LICENSE', join(stage, 'bin/legal/LICENSE.txt'))
  const programs = {
    'bin/larp.exe': 'x86-64-v3.exe',
    'bin/larp-znver5.exe': 'znver5.exe',
    'larp-launcher.exe': 'larp-launcher.exe'
  }
  const info = ['LMB-Minc ' + version + ' for Windows x64', 'version=' + version, 'release=' + version,
    'build_date=' + new Date().toISOString(), 'package_commit=' + packageCommit,
    'engine_commit=' + commit, 'launcher_commit=' + launcherCommit,
    'cpu_variants=x86-64-v3,znver5', 'config_schema=1', 'shader_replace_files=0', 'sdk_layers_included=false']
  for (const [file, name] of Object.entries(programs)) {
    const target = join(stage, file)
    copy(join(binaries, name), target)
    info.push(file + '.sha256=' + sha(target))
  }
  if (sha(join(stage, 'bin/larp.exe')) === sha(join(stage, 'bin/larp-znver5.exe')))
    throw Error('The CPU variants are identical')
  fs.writeFileSync(join(stage, 'bin/BUILD.txt'), info.join('\n') + '\n')
  fs.writeFileSync(join(stage, 'README.txt'), 'LMB-Minc ' + version +
    '\r\nExtract into a new directory. Run start-portable.cmd or larp-launcher.exe.\r\n' +
    'Supply your own game files. See README.md (English) or README.zh-CN.md (Simplified Chinese) for setup, CHANGELOG.md or CHANGELOG.zh-CN.md for release notes and bin/legal for licenses.\r\n')
  for (const doc of guides) copy(doc, join(stage, doc))
  const sums = list(stage).map(file => sha(join(stage, file)) + '  ' + file)
  fs.writeFileSync(join(stage, 'bin/SHA256SUMS.txt'), sums.join('\n') + '\n')
  const name = manifest.name
  const publish = join(work, 'publish')
  mkdir(publish)
  const zip = join(publish, name + '.zip')
  run('tar.exe', ['-a', '-cf', zip, '-C', work, folder])
  const verify = join(work, 'verify')
  mkdir(verify)
  run('tar.exe', ['-xf', zip, '-C', verify])
  const original = list(stage)
  const restored = join(verify, folder)
  if (JSON.stringify(original) !== JSON.stringify(list(restored))) throw Error('ZIP layout mismatch')
  for (const file of original) {
    if (sha(join(stage, file)) !== sha(join(restored, file))) throw Error('Corrupt ZIP member: ' + file)
  }
  for (const doc of guides) copy(doc, join(publish, doc))
  copy('FEATURES.md', join(publish, name + '.md'))
  fs.writeFileSync(zip + '.sha256', sha(zip) + '  ' + name + '.zip\n')
  const dest = resolve('target/dist', version, path.basename(work))
  mkdir(dirname(dest))
  fs.renameSync(publish, dest)
  console.log('Verified', original.length, 'files. Output:', dest)
  return dest
}

function main() {
  for (const flag of options)
    if (!['--offline', '--prepare', '--no-upstream', '--build-only'].includes(flag)) throw Error('Unknown option: ' + flag)
  if (options.has('--build-only') && options.has('--prepare')) throw Error('Select one mode')
  const version = manifest.version
  if (!read('FEATURES.md').startsWith('# LMB-Minc ' + version + ' ')) throw Error('Version mismatch')
  const commit = output('git.exe', ['rev-parse', 'HEAD'])
  mkdir('target')
  const work = fs.mkdtempSync(resolve('target/minc-'))
  try {
    if (options.has('--build-only')) {
      const dest = resolve('target/programs', version, path.basename(work))
      compile(dest)
      console.log('Programs:', dest)
      return
    }
    const sources = prepare(work)
    if (options.has('--prepare')) return
    const binaries = join(work, 'programs')
    compile(binaries)
    assemble(work, sources, binaries, version, commit)
  } finally {
    if (dirname(work) === resolve('target') && path.basename(work).startsWith('minc-'))
      fs.rmSync(work, { recursive: true, force: true })
  }
}
if (require.main === module) {
  try { main() } catch (err) { console.error(err.message); process.exitCode = 1 }
}
module.exports = { prepare, assemble }
