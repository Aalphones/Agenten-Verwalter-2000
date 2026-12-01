// Probe gegen `codex app-server` ohne Verwalter: Thread mit Vorgaben, MCP-Servern und freiem `config`
// anlegen, einen Turn schicken, Ereignisse zeilenweise drucken. Werte aus Kopfzeilen und Umgebung
// werden nie ausgegeben (mask). Nur Standardbibliothek von Node.
//
// node codex-probe.cjs --codex <codex.exe> --cwd <Ordner> --prompt "<Text>"
//   [--mcp <MCP-Konfigurationsdatei des Verwalters, %USERPROFILE%\.verwalter\mcp\<Session-ID>.json>]
//   [--config <JSON-Datei, wird in thread/start.config gemischt>]
//   [--instructions <Textdatei für developerInstructions>]
//   [--approval on-request|never]   (Standard on-request)
//   [--accept-mcp]                  (MCP-Freigaben per mcpServer/elicitation/request annehmen)
//   [--decline-commands]            (Freigaben für Befehle und Dateiänderungen ablehnen)
//   [--keep]                        (Thread speichern statt ephemeral, für --resume)
//   [--resume <Thread-ID>]          (thread/resume statt thread/start, `config` geht mit)
//   [--sandbox read-only|workspace-write|danger-full-access]   (Standard read-only)
//   [--codex-arg <Argument>]        (mehrfach; steht vor `app-server`, z. B. --dangerously-bypass-hook-trust)
//   [--hooks-list]                  (nach thread/start `hooks/list` für den Thread drucken)
//   [--no-turn]                     (nach thread/start und `hooks/list` enden, ohne Modell-Aufruf)
//
// Stand 30.11.2026, codex-cli 0.169.0-alpha.11.1: der Server "verwalter" (HTTP mit Authorization-Kopf)
// kam über config.mcp_servers auf "ready", artifact_list lief nach angenommener Freigabe durch.
'use strict';
const { spawn } = require('child_process');
const fs = require('fs');

function option(name, fallback) {
  const index = process.argv.indexOf(name);
  return index > 0 && index + 1 < process.argv.length ? process.argv[index + 1] : fallback;
}
const exe = option('--codex');
const cwd = option('--cwd', process.cwd());
const prompt = option('--prompt', 'Sag kurz Hallo.');
const approval = option('--approval', 'on-request');
const acceptMcp = process.argv.includes('--accept-mcp');
const declineCommands = process.argv.includes('--decline-commands');
const keepThread = process.argv.includes('--keep');
const resumeThread = option('--resume');
const sandbox = option('--sandbox', 'read-only');
const listHooks = process.argv.includes('--hooks-list');
const codexArgs = process.argv.flatMap((value, index) => (process.argv[index - 1] === '--codex-arg' ? [value] : []));
if (!exe) {
  console.log('--codex <codex.exe> fehlt');
  process.exit(1);
}

const secrets = [];
const config = {};
const mcpFile = option('--mcp');
if (mcpFile) {
  const servers = JSON.parse(fs.readFileSync(mcpFile, 'utf8')).mcpServers || {};
  config.mcp_servers = {};
  for (const [name, server] of Object.entries(servers)) {
    for (const value of Object.values(server.headers || {})) secrets.push(String(value), String(value).replace(/^Bearer\s+/i, ''));
    config.mcp_servers[name] = server.url ? { url: server.url, http_headers: server.headers || {} } : { command: server.command, args: server.args || [], env: server.env || {} };
  }
}
const configFile = option('--config');
if (configFile) Object.assign(config, JSON.parse(fs.readFileSync(configFile, 'utf8')));
for (const server of Object.values(config.mcp_servers || {})) {
  for (const value of [...Object.values(server.env || {}), ...Object.values(server.http_headers || {})]) {
    secrets.push(String(value), String(value).replace(/^Bearer\s+/i, ''));
  }
}
const instructionsFile = option('--instructions');
const instructions = instructionsFile ? fs.readFileSync(instructionsFile, 'utf8') : null;

function mask(text) {
  let out = String(text).replace(/Bearer\s+\S+/gi, 'Bearer ***');
  for (const secret of secrets) if (secret.length > 8) out = out.split(secret).join('***');
  return out;
}
function log(text) {
  process.stdout.write(mask(text) + '\n');
}

// Server aus `config`, deren Start noch offen ist: die Probe endet erst, wenn jeder fertig ist.
const unsettled = new Set(Object.keys(config.mcp_servers || {}));
let settled;
const allSettled = new Promise((resolve) => {
  settled = resolve;
  if (unsettled.size === 0) resolve();
});
const SETTLE_LIMIT_MS = 60000;

const child = spawn(exe, [...codexArgs, 'app-server'], { stdio: ['pipe', 'pipe', 'pipe'] });
const pending = new Map();
let nextId = 1;
let buffer = '';
let finish;
const finished = new Promise((resolve) => {
  finish = resolve;
});
function write(message) {
  child.stdin.write(JSON.stringify(message) + '\n');
}
function request(method, params) {
  const id = nextId++;
  write({ id, method, params });
  return new Promise((resolve, reject) => pending.set(id, { resolve, reject }));
}

function onMessage(msg) {
  if (msg.id !== undefined && !msg.method) {
    const waiter = pending.get(msg.id);
    if (waiter) {
      pending.delete(msg.id);
      if (msg.error) waiter.reject(msg.error);
      else waiter.resolve(msg.result);
    }
    return;
  }
  if (msg.id !== undefined && msg.method) {
    log('ANFRAGE ' + msg.method + ' ' + JSON.stringify(msg.params).slice(0, 1500));
    if (msg.method.endsWith('requestApproval')) write({ id: msg.id, result: { decision: declineCommands ? 'decline' : 'accept' } });
    else if (msg.method === 'mcpServer/elicitation/request') write({ id: msg.id, result: acceptMcp ? { action: 'accept', content: {} } : { action: 'decline' } });
    else write({ id: msg.id, error: { code: -32601, message: 'nicht unterstuetzt' } });
    return;
  }
  const method = msg.method || '';
  if (method.includes('delta') || method.startsWith('account/') || method === 'thread/tokenUsage/updated') return;
  if (method === 'mcpServer/startupStatus/updated') {
    log('MCP-STATUS ' + JSON.stringify(msg.params).slice(0, 500));
    if (msg.params.status !== 'starting') unsettled.delete(msg.params.name);
    if (unsettled.size === 0) settled();
  } else if (method === 'item/started' || method === 'item/completed') {
    const item = msg.params.item || {};
    if (item.type === 'agentMessage') {
      if (method === 'item/completed') log('ANTWORT ' + String(item.text || '').slice(0, 1500));
    } else log(method + ' ' + item.type + ' ' + JSON.stringify(item).slice(0, 700));
  } else if (method === 'turn/completed') {
    log('TURN ' + JSON.stringify(msg.params.turn ? msg.params.turn.status : msg.params));
    finish();
  } else log('NOTE ' + method + ' ' + JSON.stringify(msg.params || {}).slice(0, method.startsWith('hook/') ? 1500 : 400));
}

child.stdout.on('data', (chunk) => {
  buffer += chunk.toString('utf8');
  let index;
  while ((index = buffer.indexOf('\n')) >= 0) {
    const line = buffer.slice(0, index);
    buffer = buffer.slice(index + 1);
    if (!line.trim()) continue;
    try {
      onMessage(JSON.parse(line));
    } catch (error) {
      log('nicht lesbar: ' + line.slice(0, 200));
    }
  }
});
child.stderr.on('data', (chunk) => {
  const text = chunk.toString('utf8');
  if (/mcp|hook|error|warn/i.test(text)) log('stderr: ' + text.trim().slice(0, 500));
});

(async () => {
  const timer = setTimeout(() => {
    log('ZEITLIMIT nach 240 s');
    child.kill();
    process.exit(2);
  }, 240000);
  log('[1/3] initialize');
  await request('initialize', { clientInfo: { name: 'verwalter-probe', version: '0.0.1' } });
  write({ method: 'initialized' });
  const method = resumeThread ? 'thread/resume' : 'thread/start';
  const params = resumeThread
    ? { threadId: resumeThread, cwd }
    : { cwd, approvalPolicy: approval, sandbox, ephemeral: !keepThread };
  if (Object.keys(config).length > 0) params.config = config;
  if (instructions !== null) {
    params.developerInstructions = instructions;
    log('developerInstructions: ' + Buffer.byteLength(instructions, 'utf8') + ' Bytes');
  }
  log('[2/3] ' + method);
  const started = await request(method, params);
  log('thread ' + started.thread.id + ' · Modell ' + started.model);
  if (listHooks) {
    const listed = await request('hooks/list', { threadId: started.thread.id });
    for (const entry of listed.data || []) {
      for (const text of [...(entry.warnings || []), ...(entry.errors || []).map((error) => error.message)]) log('HOOK-MELDUNG ' + text);
      for (const hook of entry.hooks || []) log('HOOK ' + JSON.stringify(hook));
      if ((entry.hooks || []).length === 0) log('HOOK keine');
    }
  }
  if (process.argv.includes('--no-turn')) {
    clearTimeout(timer);
    child.stdin.end();
    setTimeout(() => process.exit(0), 1500);
    return;
  }
  log('[3/3] turn/start');
  await request('turn/start', { threadId: started.thread.id, effort: 'low', input: [{ type: 'text', text: prompt }] });
  await finished;
  await Promise.race([allSettled, new Promise((resolve) => setTimeout(resolve, SETTLE_LIMIT_MS).unref())]);
  if (unsettled.size > 0) log('MCP ohne Endstand: ' + [...unsettled].join(', '));
  clearTimeout(timer);
  child.stdin.end();
  setTimeout(() => process.exit(0), 3000);
})().catch((error) => {
  log('ABBRUCH ' + JSON.stringify(error).slice(0, 600));
  child.kill();
  process.exit(1);
});
