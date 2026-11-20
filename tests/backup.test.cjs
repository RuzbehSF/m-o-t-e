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
const { parseBackup, summarizeBackup } = loadTypeScriptModule(
  path.join(projectRoot, 'src/lib/backup.ts'),
);

const sampleTrack = {
  title: 'Night Drive',
  artist: 'MOTE Artist',
  album: null,
  uri: 'content://media/external/audio/media/42',
};

test('parseBackup and summarizeBackup support version 1 backups', () => {
  const raw = '\uFEFF' + JSON.stringify({
    version: 1,
    exportedAt: 1730000000000,
    favorites: [sampleTrack],
    playlists: [
      {
        name: 'Road Trip',
        tracks: [sampleTrack, { title: 'Outro', uri: 'file:///outro.mp3' }],
      },
    ],
  });

  const parsed = parseBackup(raw);
  assert.equal(parsed.version, 1);
  assert.equal(parsed.exportedAt, 1730000000000);
  assert.deepEqual(parsed.favorites, [sampleTrack]);
  assert.deepEqual(parsed.playlists, [
    {
      name: 'Road Trip',
      tracks: [sampleTrack, { title: 'Outro', artist: null, album: null, uri: 'file:///outro.mp3' }],
    },
  ]);
  assert.equal('metadataOverrides' in parsed, false);
  assert.deepEqual(summarizeBackup(parsed), { favorites: 1, playlists: 1, tracks: 2 });
});

test('parseBackup and summarizeBackup support version 2 backups and accept legacy v2 extra fields', () => {
  const payload = {
    version: 2,
    exportedAt: 1730000001000,
    favorites: [sampleTrack],
    playlists: [{ name: 'Evening', tracks: [sampleTrack] }],
    metadataOverrides: [
      { track: sampleTrack, fieldKey: 'genre', value: 'Synthwave' },
      { track: sampleTrack, fieldKey: 'album', value: '' },
    ],
    moodTags: [{ track: sampleTrack, mood: 'Dreamy' }],
    smartPlaylists: [{ name: 'Synth Mix', rulesJson: '{"match":"all","rules":[]}' }],
    pinnedHotlist: ['Top 25', 'Favorites'],
  };

  const parsed = parseBackup(JSON.stringify(payload));
  assert.deepEqual(parsed, {
    version: 2,
    exportedAt: 1730000001000,
    favorites: [sampleTrack],
    playlists: [{ name: 'Evening', tracks: [sampleTrack] }],
    metadataOverrides: [
      { track: sampleTrack, fieldKey: 'genre', value: 'Synthwave' },
      { track: sampleTrack, fieldKey: 'album', value: '' },
    ],
  });
  assert.deepEqual(summarizeBackup(parsed), {
    favorites: 1,
    playlists: 1,
    tracks: 1,
    metadataOverrides: 2,
  });
});

test('parseBackup allows version 2 backups with optional v2 fields omitted', () => {
  const parsed = parseBackup(JSON.stringify({
    version: 2,
    exportedAt: 1730000002000,
    favorites: [],
    playlists: [],
  }));
  assert.deepEqual(summarizeBackup(parsed), { favorites: 0, playlists: 0, tracks: 0 });
});

test('parseBackup rejects unsupported versions and malformed payloads', () => {
  const invalidPayloads = [
    'not-json',
    JSON.stringify({ version: 3, exportedAt: 1, favorites: [], playlists: [] }),
    JSON.stringify({ version: 0, exportedAt: 1, favorites: [], playlists: [] }),
    JSON.stringify({ version: 2, exportedAt: -1, favorites: [], playlists: [] }),
    JSON.stringify({ version: 2, exportedAt: 1, favorites: [], playlists: [{ name: '   ', tracks: [] }] }),
    JSON.stringify({ version: 2, exportedAt: 1, favorites: [{ title: 'No Uri' }], playlists: [] }),
  ];

  for (const input of invalidPayloads) {
    assert.throws(() => parseBackup(input), Error);
  }
});

test('parseBackup rejects invalid v2 metadataOverrides', () => {
  const base = {
    version: 2,
    exportedAt: 1730000003000,
    favorites: [],
    playlists: [],
  };

  const invalidCases = [
    { ...base, metadataOverrides: {} },
    { ...base, metadataOverrides: [{ track: { title: 'Missing URI' }, fieldKey: 'artist', value: 'A' }] },
    { ...base, metadataOverrides: [{ track: sampleTrack, fieldKey: '   ', value: 'A' }] },
    { ...base, metadataOverrides: [{ track: sampleTrack, fieldKey: 'year', value: 2024 }] },
  ];

  for (const payload of invalidCases) {
    assert.throws(() => parseBackup(JSON.stringify(payload)), Error);
  }
});
