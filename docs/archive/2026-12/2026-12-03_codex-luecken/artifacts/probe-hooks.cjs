// Probe: feuern PreToolUse/PostToolUse-Hooks bei apply_patch, kann PreToolUse sperren; welche Werkzeuge hat Codex.
// Aufruf: node probe-hooks.cjs <codex.exe> <leerer Ordner>
const { spawn } = require('child_process');
const fs = require('fs');
const path = require('path');
const [exe, cwd] = process.argv.slice(2);
const scratch = __dirname.replace(/\\/g, '/');
const hookLog = `${scratch}/hook-eingaben.log`;
fs.writeFileSync(`${scratch}/hook.cjs`, `const fs=require('fs');let t='';process.stdin.on('data',d=>t+=d).on('end',()=>{fs.appendFileSync(${JSON.stringify(hookLog)},process.argv[2]+' '+t.trim()+'\\n');if(process.argv[2]==='pre'&&t.includes('gesperrt.txt'))process.stdout.write(JSON.stringify({hookSpecificOutput:{hookEventName:'PreToolUse',permissionDecision:'deny',permissionDecisionReason:'Probe sperrt gesperrt.txt'}}))});`);
fs.rmSync(hookLog, { force: true });
const group = (phase) => [{ matcher: '.*', hooks: [{ type: 'command', command: `node '${scratch}/hook.cjs' ${phase}`, timeout: 60 }] }];
const hooks = { PreToolUse: group('pre'), PostToolUse: group('post') };

const server = spawn(exe, ['app-server'], { cwd, stdio: ['pipe', 'pipe', 'ignore'] });
const pending = new Map(); let nextId = 0, buffer = ''; const turns = [];
const send = (m) => server.stdin.write(JSON.stringify(m) + '\n');
const call = (method, params) => new Promise((resolve, reject) => { const id = ++nextId; pending.set(id, { resolve, reject }); send({ id, method, params }); });
const log = (t) => process.stdout.write(t + '\n');
server.stdout.on('data', (chunk) => {
  buffer += chunk; let end;
  while ((end = buffer.indexOf('\n')) >= 0) {
    const m = JSON.parse(buffer.slice(0, end)); buffer = buffer.slice(end + 1);
    if (m.method && m.id !== undefined) { log('ANFRAGE ' + m.method); send({ id: m.id, result: { decision: 'accept' } }); }
    else if (m.id !== undefined) { const p = pending.get(m.id); m.error ? p.reject(new Error(JSON.stringify(m.error))) : p.resolve(m.result); }
    else if (m.method === 'item/completed' || m.method === 'item/started') { const i = m.params.item; if (!['userMessage', 'reasoning'].includes(i.type)) log(m.method + ' ' + JSON.stringify(i).slice(0, i.type === 'agentMessage' ? 1500 : 350)); }
    else if (m.method === 'turn/plan/updated') log('PLAN ' + JSON.stringify(m.params.plan));
    else if (m.method === 'turn/completed') { log('TURN ' + m.params.turn.status); turns.shift()?.(); }
  }
});
async function turn(threadId, text) { const done = new Promise((r) => turns.push(r)); await call('turn/start', { threadId, effort: 'low', input: [{ type: 'text', text }] }); await done; }
async function main() {
  await call('initialize', { clientInfo: { name: 'verwalter-probe', version: '0.0.0' } }); send({ method: 'initialized' });
  log('[1/4] Hook-Vertrauen holen');
  const helper = await call('thread/start', { cwd, ephemeral: true, config: { hooks } });
  const listed = (await call('hooks/list', { threadId: helper.thread.id })).data.flatMap((d) => d.hooks).filter((h) => h.source === 'sessionFlags');
  await call('thread/unsubscribe', { threadId: helper.thread.id });
  const state = Object.fromEntries(listed.map((h) => [h.key, { trusted_hash: h.currentHash }]));
  const thread = await call('thread/start', { cwd, approvalPolicy: 'on-request', sandbox: 'workspace-write', config: { hooks: { ...hooks, state } } });
  log('[2/4] Dateiaenderungen per apply_patch');
  await turn(thread.thread.id, 'Test. Use apply_patch (not shell commands) twice, separately: first create file erlaubt.txt with content "a", then create file gesperrt.txt with content "b". If one is blocked, do not retry or work around it. Reply with one line per file.');
  log('[3/4] Aufgabenliste und Werkzeuge');
  await turn(thread.thread.id, 'Test, change nothing. First try to record a two step plan with your plan/todo tool (update_plan) and say whether such a tool exists. Then print the exact names of all tools available to you, including every nested tool inside exec.');
  log('[4/4] Unteragent, Bild, Warten');
  await turn(thread.thread.id, 'Test: spawn one sub-agent that runs the shell command `echo unter` and replies with the output; wait for it. Then sleep 2 seconds with your sleep tool. Reply "ok".');
  log('Dateien: ' + fs.readdirSync(cwd).join(', '));
  log('--- Hook-Eingaben'); log(fs.existsSync(hookLog) ? fs.readFileSync(hookLog, 'utf8').split('\n').map((l) => l.slice(0, 500)).join('\n') : '(keine)');
  server.stdin.end(); setTimeout(() => process.exit(0), 1000);
}
main().catch((e) => { log('FEHLER ' + e.message); process.exit(1); });
setTimeout(() => { log('ZEITLIMIT'); server.kill(); process.exit(2); }, 420000);
