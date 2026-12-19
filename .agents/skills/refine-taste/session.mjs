#!/usr/bin/env node
// Refinement sessions for taste canvases. No dependencies.
//   node session.mjs serve <taste-dir>   print the URL of this taste dir's server, starting one if needed
//   node session.mjs wait <taste-dir>[/<slug>]   block until feedback is sent, print it, exit
//   node session.mjs reply <taste-dir>/<slug> <text>   answer on the page (a question, not a version)
import { createServer } from 'node:http'
import { spawn } from 'node:child_process'
import { randomUUID } from 'node:crypto'
import { readFileSync, writeFileSync, mkdirSync, readdirSync, renameSync, existsSync, statSync, realpathSync, lstatSync } from 'node:fs'
import { join, resolve, extname, dirname, basename, sep, isAbsolute, relative } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const [cmd, dirArg = 'taste', portArg = '4848'] = process.argv.slice(2)
// a relative path is also looked for above the working folder, so taste/ is found from inside it
let arg = resolve(dirArg)
for (let d = dirname(process.cwd()); !existsSync(arg) && !isAbsolute(dirArg) && d !== dirname(d); d = dirname(d)) arg = join(d, dirArg)
if (cmd && !existsSync(arg)) {
  console.log(`No ${dirArg} in ${process.cwd()} or above it: run from the project that holds taste/.`)
  process.exit(1)
}
const isCanvas = existsSync(join(arg, 'index.html')) || existsSync(join(arg, 'canvas.js'))
const root = isCanvas ? dirname(arg) : arg // the taste dir
const rootReal = realpathSync(root)
const realPathInsideRoot = (path) => {
  try {
    const real = realpathSync(path)
    return real === rootReal || real.startsWith(rootReal + sep) ? real : null
  } catch {
    return null
  }
}

// Published versions are the `versions` list in the viewer; a vN file alone is not published yet.
function publishedFiles(slug) {
  const shell = realPathInsideRoot(join(root, slug, 'index.html'))
  if (!shell) return []
  return [...readFileSync(shell, 'utf8').matchAll(/file:\s*'(v\d+\.html)'/g)].map((m) => m[1])
}

function state(slug) {
  const files = publishedFiles(slug)
  const count = files.length
  // Ignore symlinked feedback directories/files outside this taste root.
  const dir = realPathInsideRoot(join(root, slug, 'feedback'))
  const messages = dir
    ? readdirSync(dir)
        .filter((name) => name.endsWith('.json'))
        .map((name) => ({ name, file: realPathInsideRoot(join(dir, name)) }))
        .filter((entry) => entry.file)
        .sort((a, b) => statSync(a.file).mtimeMs - statSync(b.file).mtimeMs || a.name.localeCompare(b.name))
    : []
  let message = null
  try {
    const last = messages.at(-1)
    message = last ? JSON.parse(readFileSync(last.file, 'utf8')) : null
  } catch {}
  const current = message && message.at === count
  return {
    count,
    latest: files.at(-1) || 'index.html',
    working: !!(current && !message.reply),
    reply: current && message.reply ? message.text : null,
  }
}

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.svg': 'image/svg+xml', '.mp4': 'video/mp4', '.webm': 'video/webm', '.woff2': 'font/woff2', '.mp3': 'audio/mpeg', '.wav': 'audio/wav' }
// the queue holds the user's comments: kept out of git in any repo
const queue = (dir) => {
  mkdirSync(dir, { recursive: true })
  const safeDir = realPathInsideRoot(dir)
  if (!safeDir) throw new Error('feedback directory escapes taste root')
  const ignore = join(safeDir, '.gitignore')
  try {
    if (!lstatSync(ignore).isFile() || !realPathInsideRoot(ignore)) throw new Error('feedback ignore file is not a regular in-root file')
    const contents = readFileSync(ignore, 'utf8')
    if (!contents.split(/\r?\n/).includes('*')) writeFileSync(ignore, `${contents}${contents.endsWith('\n') || !contents ? '' : '\n'}*\n`)
  } catch (error) {
    if (error.code !== 'ENOENT') throw error
    writeFileSync(ignore, '*\n', { flag: 'wx', mode: 0o600 })
  }
  return safeDir
}
const slugOk = (s) => /^[^/\\]+$/.test(s || '') && s !== '..' && !!realPathInsideRoot(join(root, s, 'index.html')) // any folder name, never a path or symlink outside root

// serve: reuse this dir's server, else start one detached on the first free port from 4848 (a
// server for another dir keeps its port); prints the URL and exits, so it never blocks the agent
async function serve() {
  const ours = async (p) => {
    try { return (await (await fetch(`http://127.0.0.1:${p}/__root`, { signal: AbortSignal.timeout(500) })).json()).root === root } catch { return null }
  }
  for (let p = 4848; p < 4868; p++) {
    let up = await ours(p)
    if (up === null) {
      let childExited = false
      const child = spawn(process.execPath, [fileURLToPath(import.meta.url), 'listen', root, String(p)], { detached: true, stdio: 'ignore' })
      child.once('error', () => { childExited = true })
      child.once('exit', () => { childExited = true })
      child.unref()
      for (let i = 0; i < 30 && up === null && !childExited; i++) {
        await new Promise((r) => setTimeout(r, 100))
        up = await ours(p)
      }
      if (!up) continue
    }
    if (up) return console.log(`http://localhost:${p}/`)
  }
  console.error('No session server could start on ports 4848–4867.')
  process.exitCode = 1
}

function listen() {
  const port = +portArg
  const local = new Set([`localhost:${port}`, `127.0.0.1:${port}`])
  createServer((req, res) => {
    const json = (code, body) => { res.writeHead(code, { 'content-type': 'application/json', 'cache-control': 'no-store' }); res.end(JSON.stringify(body)) }
    // Only this machine's own pages: a Host that isn't ours is DNS rebinding; feedback must come
    // from a page served here (same Origin, JSON body), so no other site can post into the queue.
    if (!local.has(req.headers.host)) return json(403, {})
    let url
    try { url = new URL(req.url, 'http://x'); decodeURIComponent(url.pathname) } catch { return json(400, {}) }
    const slug = url.searchParams.get('slug')
    if (url.pathname === '/__session.js') { res.writeHead(200, { 'content-type': 'text/javascript', 'cache-control': 'no-store' }); return res.end(readFileSync(join(here, 'session.js'))) }
    if (url.pathname === '/__root') return json(200, { root })
    if (url.pathname === '/__state') return slugOk(slug) ? json(200, state(slug)) : json(404, {})
    if (url.pathname === '/__feedback' && req.method === 'POST') {
      const origin = req.headers.origin
      if (!origin || !local.has(origin.replace(/^http:\/\//, '')) || !/^application\/json\b/.test(req.headers['content-type'] || '')) return json(403, {})
      if (!slugOk(slug)) return json(404, {})
      const chunks = []
      let size = 0
      let oversized = false
      req.on('data', (chunk) => {
        if (oversized) return
        size += chunk.length
        if (size > 1e6) {
          oversized = true
          json(413, {})
          req.resume()
          return
        }
        chunks.push(chunk)
      })
      req.on('end', () => {
        if (oversized) return
        let f
        try { f = JSON.parse(Buffer.concat(chunks).toString('utf8')) } catch { return json(400, {}) }
        const text = typeof f?.text === 'string' ? f.text.trim() : ''
        const file = typeof f?.file === 'string' ? f.file : ''
        const published = publishedFiles(slug)
        if (!text || !(file === 'index.html' || published.includes(file))) return json(400, {})
        let dir
        try {
          dir = queue(join(root, slug, 'feedback'))
          writeFileSync(
            join(dir, `${Date.now()}-${randomUUID()}.json`),
            JSON.stringify({ slug, file, at: state(slug).count, text }, null, 2),
            { flag: 'wx', mode: 0o600 },
          )
        } catch {
          return json(403, {})
        }
        json(200, state(slug))
      })
      return
    }
    if (url.pathname === '/') {
      const slugs = readdirSync(root).filter((s) => realPathInsideRoot(join(root, s, 'index.html')))
      res.writeHead(200, { 'content-type': 'text/html' })
      return res.end(`<!doctype html><meta charset="utf-8"><title>Taste</title><body style="font:14px/1.8 system-ui;margin:40px">${slugs.map((s) => `<a href="/${encodeURIComponent(s)}/">${s.replace(/[&<>]/g, '')}</a>`).join('<br>')}`)
    }
    let file = resolve(root, '.' + decodeURIComponent(url.pathname))
    if (file !== root && !file.startsWith(root + sep)) return json(403, {})
    if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html')
    file = realPathInsideRoot(file)
    if (!file) return json(404, {})
    const type = TYPES[extname(file)] || 'application/octet-stream'
    let data = readFileSync(file)
    if (type === 'text/html') {
      const page = relative(root, file).split(sep)
      const pageSlug = page[0]
      const pageFile = page.slice(1).join('/') || 'index.html'
      const snapshot = slugOk(pageSlug) ? { count: publishedFiles(pageSlug).length, file: pageFile } : null
      const snapshotScript = snapshot
        ? `<script>window.__tasteSessionSnapshot=${JSON.stringify(snapshot)};</script>`
        : ''
      const sessionScript = '<script src="/__session.js" defer></script>'
      data = String(data).replace(/<\/head>/i, `${snapshotScript}${sessionScript}</head>`)
    }
    res.writeHead(200, { 'content-type': type, 'cache-control': 'no-store' })
    res.end(data)
  }).listen(port, '127.0.0.1')
}

// wait: oldest unseen feedback under <dir> (a canvas, or every canvas in a taste dir)
async function wait() {
  const dirs = isCanvas ? [join(arg, 'feedback')] : readdirSync(root).map((slug) => join(root, slug, 'feedback'))
  for (;;) {
    const candidates = []
    for (const dir of dirs) {
      const safeDir = realPathInsideRoot(dir)
      if (!safeDir || !existsSync(safeDir)) continue
      const slug = isCanvas ? basename(arg) : basename(dirname(dir))
      for (const name of readdirSync(safeDir).filter((entry) => /^[\w-]+\.json$/.test(entry) && !entry.endsWith('.reply.json'))) {
        const source = join(safeDir, name)
        try {
          const info = lstatSync(source)
          if (!info.isFile() || !realPathInsideRoot(source)) continue
          candidates.push({ safeDir, source, name, slug, mtime: info.mtimeMs })
        } catch {}
      }
    }

    // Choose the oldest message across every canvas before claiming it.
    candidates.sort((a, b) => a.mtime - b.mtime || a.name.localeCompare(b.name) || a.slug.localeCompare(b.slug))
    for (const candidate of candidates) {
      const seen = join(candidate.safeDir, candidate.name.replace('.json', '.seen.json'))
      try { renameSync(candidate.source, seen) } catch { continue }

      let feedback
      try {
        if (!lstatSync(seen).isFile() || !realPathInsideRoot(seen)) continue
        feedback = JSON.parse(readFileSync(seen, 'utf8'))
      } catch { continue }
      if (
        !feedback ||
        typeof feedback !== 'object' ||
        feedback.slug !== candidate.slug ||
        typeof feedback.text !== 'string' ||
        typeof feedback.file !== 'string'
      ) continue

      const current = state(candidate.slug)
      // Before v1 is published, the reviewed canvas is index.html. Once the
      // viewer takes over that URL, retain the original target as v1.html.
      const published = publishedFiles(candidate.slug)
      const target = feedback.file === 'index.html' && feedback.at === 0 && published.includes('v1.html')
        ? 'v1.html'
        : feedback.file
      console.log(`Feedback on ${join(root, candidate.slug, target)} (latest: ${current.latest}, ${current.count} versions)\n\n${feedback.text}`)
      return
    }
    await new Promise((r) => setTimeout(r, 1000))
  }
}

function reply() {
  const text = process.argv.slice(4).join(' ').trim()
  if (!isCanvas || !text) return console.log('node session.mjs reply <taste-dir>/<slug> <text>')
  const slug = arg.split(sep).at(-1)
  writeFileSync(join(queue(join(arg, 'feedback')), `${Date.now()}-${randomUUID()}.reply.json`), JSON.stringify({ slug, reply: true, at: state(slug).count, text }, null, 2), { flag: 'wx', mode: 0o600 })
  console.log('Shown on the page. Run wait again for the answer.')
}

if (cmd === 'serve') serve()
else if (cmd === 'listen') listen()
else if (cmd === 'wait') wait()
else if (cmd === 'reply') reply()
else console.log('node session.mjs serve <taste-dir> | wait <taste-dir>[/<slug>] | reply <taste-dir>/<slug> <text>')
