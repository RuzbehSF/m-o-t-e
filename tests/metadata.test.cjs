const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const Module = require('node:module');
const ts = require('typescript');

function loadTypeScriptModule(filePath) {
  const source = fs.readFileSync(filePath, 'utf8');
  const { outputText } = ts.transpileModule(source, {
    compilerOptions: {
      module: ts.ModuleKind.CommonJS,
      target: ts.ScriptTarget.ES2021,
    },
  });
  const loaded = new Module(filePath, module);
  loaded.filename = filePath;
  loaded.paths = Module._nodeModulePaths(path.dirname(filePath));
  loaded._compile(outputText, filePath);
  return loaded.exports;
}

const projectRoot = path.resolve(__dirname, '..');
const { sanitizeTagText } = loadTypeScriptModule(
  path.join(projectRoot, 'src/lib/browser-audio-metadata.ts'),
);

test('sanitizeTagText cleans telegram handles, domains, and orphan punctuation', () => {
  assert.equal(sanitizeTagText('ros3 gold • @owji_rap'), 'ros3 gold');
  assert.equal(sanitizeTagText('ros3 gold ● @owji_rap'), 'ros3 gold');
  assert.equal(sanitizeTagText('? @FullArchive_HipHop'), undefined);
  assert.equal(sanitizeTagText('@Hip_Hop_Archive'), undefined);
  assert.equal(sanitizeTagText('Roadmusic.ir'), undefined);
  assert.equal(sanitizeTagText('Balast - SolAhang.Com'), 'Balast');
  assert.equal(sanitizeTagText('Single'), 'Single');
});
