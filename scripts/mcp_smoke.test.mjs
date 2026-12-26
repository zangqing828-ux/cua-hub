import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

// The scripts run "<binary> serve". Use Node as the binary and a local
// script named "serve" as a stdio peer, without touching a real desktop.
const peer = `
const lines = require('node:readline').createInterface({ input: process.stdin });
lines.on('line', (line) => {
  const { id, method, params, result } = JSON.parse(line);
  const reply = (body) => console.log(JSON.stringify({ jsonrpc: '2.0', id, ...body }));
  if (method === 'initialize') return reply({ result: { serverInfo: { name: 'mock' } } });
  if (method === 'tools/list') return reply({ result: { tools: [] } });
  if (params?.name === 'replay_run') {
    return reply({ method: 'elicitation/create', params: { message: 'Mock replay' } });
  }
  reply({ result: { isError: result?.action === 'decline', content: [{ type: 'text', text: 'mock' }] } });
});
`;

for (const [script, marker] of [
  ['mcp_smoke.mjs', 'MCP_SMOKE_OK'],
  ['mcp_elicit_test.mjs', 'ELICIT_SMOKE_OK'],
]) {
  for (const override of [false, true]) {
    test(`${script} exits promptly with the ${override ? 'explicit' : 'default'} binary`, (t) => {
      const cwd = fs.mkdtempSync(path.join(os.tmpdir(), 'cua-smoke-'));
      t.after(() => fs.rmSync(cwd, { recursive: true, force: true }));
      const name = override ? 'custom binary' : 'target/debug/cua-hub';
      const bin = path.join(cwd, process.platform === 'win32' ? name + '.exe' : name);
      fs.mkdirSync(path.dirname(bin), { recursive: true });
      if (process.platform === 'win32') fs.copyFileSync(process.execPath, bin);
      else fs.symlinkSync(process.execPath, bin);
      fs.writeFileSync(path.join(cwd, 'serve'), peer);

      const args = [fileURLToPath(new URL(script, import.meta.url))];
      if (override) args.push(bin);
      const run = spawnSync(process.execPath, args, { cwd, encoding: 'utf8', timeout: 5000 });
      assert.ifError(run.error);
      assert.equal(run.status, 0, run.stderr);
      assert.ok(run.stdout.includes(marker), run.stdout);
    });
  }
}
