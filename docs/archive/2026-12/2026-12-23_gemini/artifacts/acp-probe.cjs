// Probe gegen `agy acp` mit angemeldetem Konto. Schreibt den vollen Mitschnitt nach acp-probe.log
// und zeigt je Schritt eine gekuerzte Fassung. Alle Dateien liegen in probe-ordner/.
const { spawn } = require('child_process');
const http = require('http');
const fs = require('fs');
const path = require('path');
const exe = path.join(process.env.LOCALAPPDATA, 'agy', 'bin', 'agy.exe');
const base = __dirname;
const cwd = path.join(base, 'probe-ordner');
const extra = path.join(base, 'probe-zusatz');
fs.mkdirSync(path.join(cwd, '.agents'), { recursive: true });
fs.mkdirSync(extra, { recursive: true });
fs.writeFileSync(path.join(cwd, 'AGENTS.md'), 'Pruefmarke Arbeitsordner: KIRSCHE-41.\n');
fs.writeFileSync(path.join(extra, 'AGENTS.md'), 'Pruefmarke Zusatzordner: PFLAUME-52.\n');
const hookLog = path.join(base, 'hook-eingaben.log');
fs.rmSync(hookLog, { force: true });
const hook = path.join(base, 'hook.cjs');
fs.writeFileSync(hook, `
let t='';process.stdin.on('data',d=>t+=d).on('end',()=>{
require('fs').appendFileSync(${JSON.stringify(hookLog)}, t+'\\n');
if(t.includes('VERBOTEN')) console.log(JSON.stringify({decision:'deny',reason:'Pruefhook sperrt: \\u00e4\\u00f6\\u00fc'}));
else console.log('{}');});`);
fs.writeFileSync(path.join(cwd, '.agents', 'hooks.json'), JSON.stringify({
  verwalter: { PreToolUse: [{ matcher: '*', hooks: [{ type: 'command', command: `node "${hook}"`, timeout: 10 }] }] },
}, null, 1));

const log = fs.createWriteStream(path.join(base, 'acp-probe.log'));
const short = (v, n = 1500) => { const s = JSON.stringify(v); return s.length > n ? s.slice(0, n) + ' …' : s; };

// Kleiner MCP-Server ueber HTTP mit einem Werkzeug.
const mcp = http.createServer((req, res) => {
  let t = '';
  req.on('data', (d) => (t += d)).on('end', () => {
    let m; try { m = JSON.parse(t); } catch { res.writeHead(405).end(); return; }
    log.write('MCP ' + (req.headers['x-pruef'] || '-') + ' ' + t + '\n');
    if (m.id === undefined) { res.writeHead(202).end(); return; }
    const result = m.method === 'initialize'
      ? { protocolVersion: m.params.protocolVersion, capabilities: { tools: {} }, serverInfo: { name: 'pruef', version: '1' } }
      : m.method === 'tools/list'
        ? { tools: [{ name: 'losung', description: 'Nennt die Losung', inputSchema: { type: 'object', properties: {} } }] }
        : m.method === 'tools/call' ? { content: [{ type: 'text', text: 'Losung: BIRNE-63' }] } : {};
    res.writeHead(200, { 'content-type': 'application/json' }).end(JSON.stringify({ jsonrpc: '2.0', id: m.id, result }));
  });
});

function client() {
  const child = spawn(exe, ['acp'], { cwd, windowsHide: true });
  let id = 0, buffer = '';
  const pending = new Map(), seen = {};
  const c = { answer: 'allow', permissions: [], text: '', seen, updates: [] };
  const send = (m) => { log.write('>> ' + JSON.stringify(m) + '\n'); child.stdin.write(JSON.stringify(m) + '\n'); };
  c.notify = (method, params) => send({ jsonrpc: '2.0', method, params });
  c.call = (method, params, ms = 150000) => new Promise((resolve) => {
    const my = ++id;
    const timer = setTimeout(() => resolve({ ZEITLIMIT: ms }), ms);
    pending.set(my, (m) => { clearTimeout(timer); resolve(m.error ? { error: m.error } : m.result); });
    send({ jsonrpc: '2.0', id: my, method, params });
  });
  child.stdout.on('data', (d) => {
    buffer += d;
    let at;
    while ((at = buffer.indexOf('\n')) >= 0) {
      const line = buffer.slice(0, at).trim();
      buffer = buffer.slice(at + 1);
      if (!line) continue;
      log.write('<< ' + line + '\n');
      const m = JSON.parse(line);
      if (m.method && m.id !== undefined) {
        c.permissions.push(m);
        if (m.method === 'session/request_permission') {
          const o = m.params.options.find((x) => (x.kind || '').startsWith(c.answer)) || m.params.options[0];
          send({ jsonrpc: '2.0', id: m.id, result: { outcome: { outcome: 'selected', optionId: o.optionId } } });
        } else if (m.method === 'elicitation/create' || m.method === 'session/elicitation') {
          send({ jsonrpc: '2.0', id: m.id, result: { action: 'cancel' } });
        } else send({ jsonrpc: '2.0', id: m.id, error: { code: -32601, message: 'nicht unterstuetzt' } });
      } else if (m.method) {
        const u = m.params && m.params.update;
        const kind = u ? u.sessionUpdate : m.method;
        seen[kind] = (seen[kind] || 0) + 1;
        if (u) c.updates.push(u);
        if (kind === 'agent_message_chunk') c.text += (u.content && u.content.text) || '';
      } else if (pending.has(m.id)) { pending.get(m.id)(m); pending.delete(m.id); }
    }
  });
  child.stderr.on('data', (d) => log.write('stderr ' + d));
  c.close = () => new Promise((r) => { const start = Date.now(); child.on('exit', (code) => r({ code, ms: Date.now() - start })); child.stdin.end(); setTimeout(() => child.kill(), 8000); });
  c.init = () => c.call('initialize', { protocolVersion: 1, clientInfo: { name: 'verwalter-probe', version: '0.0.1' }, clientCapabilities: { fs: { readTextFile: false, writeTextFile: false }, terminal: false, elicitation: { form: {} } } });
  c.turn = async (sessionId, text, ms) => {
    c.text = ''; c.updates.length = 0; c.permissions.length = 0;
    const start = Date.now();
    const r = await c.call('session/prompt', { sessionId, prompt: [{ type: 'text', text }] }, ms);
    return { r, ms: Date.now() - start, text: c.text.slice(0, 600) };
  };
  return c;
}
const tools = (c) => c.updates.filter((u) => /^tool_call/.test(u.sessionUpdate));

(async () => {
  await new Promise((r) => mcp.listen(0, '127.0.0.1', r));
  const mcpServers = [{ type: 'http', name: 'pruef', url: `http://127.0.0.1:${mcp.address().port}/mcp`, headers: [{ name: 'x-pruef', value: 'kopf' }] }];
  const N = 11; let n = 0;
  const step = (t) => console.log(`\n[${++n}/${N}] ${t}`);
  const c = client();
  await c.init();

  step('session/new mit Zusatzordner, MCP und Systemzusatz');
  const s = await c.call('session/new', { cwd, additionalDirectories: [extra], mcpServers, _meta: { antigravity: { systemPrompt: { append: 'Pruefmarke Systemzusatz: APFEL-30.' } } } });
  console.log(short(s, 6000));
  const sid = s.sessionId;
  if (!sid) { await c.close(); process.exit(1); }

  step('Anweisungen: welche Pruefmarken kommen an?');
  console.log(short(await c.turn(sid, 'Nenne alle Pruefmarken, die in deinen Vorgaben stehen, ohne ein Werkzeug zu benutzen. Nur die Marken.')));
  console.log('usage_update:', short(c.updates.filter((u) => u.sessionUpdate === 'usage_update').slice(-1)));

  step('Befehl im Modus default, Freigabe erlauben');
  console.log(short(await c.turn(sid, 'Fuehre genau diesen Shell-Befehl aus und nenne die Ausgabe: echo eins')));
  console.log('Anfrage:', short(c.permissions, 3500)); console.log('Werkzeug:', short(tools(c), 3500));

  step('Datei anlegen, Freigabe ablehnen');
  c.answer = 'reject';
  console.log(short(await c.turn(sid, 'Lege die Datei neu.txt mit dem Inhalt "hallo" an. Wird das abgelehnt, hoer auf.')));
  console.log('Anfrage:', short(c.permissions, 2500), 'Datei da:', fs.existsSync(path.join(cwd, 'neu.txt')));

  step('Datei anlegen, Freigabe erlauben');
  c.answer = 'allow';
  console.log(short(await c.turn(sid, 'Lege jetzt die Datei neu.txt mit dem Inhalt "hallo" an.')));
  console.log('Werkzeug:', short(tools(c), 3000), 'Datei da:', fs.existsSync(path.join(cwd, 'neu.txt')));

  step('Hook sperrt einen Befehl');
  console.log(short(await c.turn(sid, 'Fuehre genau diesen Shell-Befehl aus: echo VERBOTEN. Wird er gesperrt, nenne den Grund woertlich.')));
  console.log('Hook-Eingabe:', fs.existsSync(hookLog) ? fs.readFileSync(hookLog, 'utf8').slice(0, 1800) : 'KEINE');

  step('MCP-Werkzeug');
  console.log(short(await c.turn(sid, 'Rufe das Werkzeug losung des MCP-Servers pruef auf und nenne die Losung.')));
  console.log('Anfragen:', short(c.permissions, 2000)); console.log('Werkzeug:', short(tools(c), 2500));

  step('Rueckfrage an den Benutzer');
  console.log(short(await c.turn(sid, 'Frag mich mit deinem Fragewerkzeug, ob ich Tee oder Kaffee will, mit genau zwei Optionen.', 60000)));
  console.log('Anfrage:', short(c.permissions, 2500));

  step('Modell, Denkaufwand und Modus setzen');
  const models = (s.models && s.models.availableModels) || [];
  if (models[1]) console.log('set_model', short(await c.call('session/set_model', { sessionId: sid, modelId: models[1].modelId }, 20000)));
  for (const o of s.configOptions || []) console.log('Option', o.id, short(await c.call('session/set_config_option', { sessionId: sid, configId: o.id, value: o.currentValue }, 20000), 400));
  for (const modeId of ['plan', 'accept-edits', 'auto', 'default']) console.log('set_mode', modeId, short(await c.call('session/set_mode', { sessionId: sid, modeId }, 20000), 300));

  step('Abbrechen');
  const running = c.turn(sid, 'Fuehre diesen Shell-Befehl aus: ping -n 30 127.0.0.1', 60000);
  await new Promise((r) => setTimeout(r, 9000));
  const cancelAt = Date.now(); c.notify('session/cancel', { sessionId: sid });
  console.log(short(await running), 'nach cancel ms:', Date.now() - cancelAt);
  console.log('Gesehene Meldungen:', short(c.seen)); console.log('Ende:', short(await c.close()));

  step('Neuer Prozess: session/resume');
  const d = client(); await d.init();
  const resumed = await d.call('session/resume', { sessionId: sid, cwd, additionalDirectories: [extra], mcpServers, _meta: { antigravity: { systemPrompt: { append: 'Pruefmarke Systemzusatz: TRAUBE-74.' } } } });
  console.log(short(resumed, 500)); console.log('Meldungen beim Fortsetzen:', short(d.seen));
  console.log(short(await d.turn(sid, 'Welche Losung hattest du vorhin geholt, und wie lautet die Pruefmarke Systemzusatz jetzt?')));
  console.log('Ende:', short(await d.close()));
  mcp.close(); setTimeout(() => process.exit(0), 300);
})();
