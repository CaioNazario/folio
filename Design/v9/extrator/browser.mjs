// A small DevTools client: headless Chromium, no dependencies (Node 22).
import { spawn } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, existsSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

const BINARY = process.env.CHROMIUM ?? 'chromium'
const wait = ms => new Promise(done => setTimeout(done, ms))

async function portOf(profile) {
  const file = join(profile, 'DevToolsActivePort')
  for (let i = 0; i < 100; i++) {
    if (existsSync(file) && readFileSync(file, 'utf8').includes('\n')) return readFileSync(file, 'utf8').split('\n')[0]
    await wait(100)
  }
  throw Error('o Chromium não abriu')
}

function client(socket) {
  const waiting = new Map()
  let last = 0
  socket.onmessage = ({ data }) => {
    const { id, result, error } = JSON.parse(data)
    const call = waiting.get(id)
    if (!call) return
    waiting.delete(id)
    if (error) call.reject(Error(error.message))
    else call.resolve(result)
  }
  return (method, params = {}) => new Promise((resolve, reject) => {
    waiting.set(++last, { resolve, reject })
    socket.send(JSON.stringify({ id: last, method, params }))
  })
}

export async function openPage(url) {
  const profile = mkdtempSync(join(tmpdir(), 'folio-v9-'))
  const child = spawn(BINARY, ['--headless=new', '--disable-gpu', '--no-first-run', '--hide-scrollbars', '--force-color-profile=srgb', '--remote-debugging-port=0', `--user-data-dir=${profile}`, 'about:blank'], { stdio: 'ignore' })
  const port = await portOf(profile)
  const pages = await (await fetch(`http://127.0.0.1:${port}/json`)).json()
  const socket = new WebSocket(pages.find(p => p.type === 'page').webSocketDebuggerUrl)
  await new Promise((done, fail) => { socket.onopen = done; socket.onerror = fail })
  const send = client(socket)
  for (const domain of ['Page', 'DOM', 'CSS', 'Runtime']) await send(`${domain}.enable`)
  const evaluate = async expression => {
    const { result, exceptionDetails } = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })
    if (exceptionDetails) throw Error(`${exceptionDetails.exception?.description ?? exceptionDetails.text}\n${expression.slice(0, 200)}`)
    return result.value
  }
  const resize = (width, height) => send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false })
  await resize(1440, 978)
  await send('Page.navigate', { url })
  await wait(700)
  await evaluate('document.fonts.ready.then(()=>true)')
  const close = async () => {
    await send('Browser.close').catch(() => child.kill())
    await wait(300)
    rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
  }
  return { send, evaluate, resize, wait, close }
}
