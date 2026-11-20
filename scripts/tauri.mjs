import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, readFileSync, writeFileSync, mkdirSync, renameSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const androidRoot = resolve(projectRoot, 'src-tauri/gen/android/app/src');
const mainManifest = resolve(androidRoot, 'main/AndroidManifest.xml');
const debugManifest = resolve(androidRoot, 'debug/AndroidManifest.xml');
const debugManifestTemplate = resolve(projectRoot, 'src-tauri/android/AndroidManifest.debug.xml');
const backupRulesTemplate = resolve(projectRoot, 'src-tauri/android/backup_rules.xml');
const dataExtractionRulesTemplate = resolve(projectRoot, 'src-tauri/android/data_extraction_rules.xml');
const mainResources = resolve(androidRoot, 'main/res/xml');
const androidSigningProperties = resolve(projectRoot, 'src-tauri/gen/android/mote.local.properties');
const cliEntry = resolve(projectRoot, 'node_modules/@tauri-apps/cli/tauri.js');
const args = process.argv.slice(2);
if (args[0] === '--') args.shift();

function getPersistedAndroidSigningPropertiesPath() {
  if (!existsSync(androidSigningProperties)) return undefined;
  const contents = readFileSync(androidSigningProperties, 'utf8');
  const match = contents.match(/^\s*mote\.android\.signingProperties\s*=\s*(.*?)\s*$/m);
  return match?.[1] ? resolve(projectRoot, match[1]) : undefined;
}

function getAndroidSigningPropertiesCandidates() {
  const rawExplicitPath = process.env.MOTE_ANDROID_SIGNING_PROPERTIES?.trim();
  const explicitPath = rawExplicitPath?.replace(/^['"]|['"]$/g, '');
  const candidates = [
    explicitPath ? resolve(projectRoot, explicitPath) : undefined,
    resolve(projectRoot, 'src-tauri/signing/keystore.properties'),
    getPersistedAndroidSigningPropertiesPath(),
    process.env.USERPROFILE
      ? resolve(process.env.USERPROFILE, 'AppData', 'Local', 'Mote', 'signing', 'keystore.properties')
      : undefined,
    process.env.LOCALAPPDATA
      ? resolve(process.env.LOCALAPPDATA, 'Mote', 'signing', 'keystore.properties')
      : undefined,
    resolve(homedir(), '.mote', 'signing', 'keystore.properties'),
  ].filter(Boolean);
  return [...new Set(candidates)];
}

function parseAndroidSigningProperties(contents) {
  // Accept normal Windows/Unix line endings and repair files previously written
  // with literal "\\n" separators by older setup scripts.
  const lines = contents.includes('\\n') && !contents.includes('\n')
    ? contents.split(/\\r?\\n/)
    : contents.split(/\r?\n/);
  const properties = new Map();
  for (const line of lines) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith('#') || trimmed.startsWith('!')) continue;
    const separator = trimmed.indexOf('=');
    if (separator < 1) continue;
    properties.set(trimmed.slice(0, separator).trim(), trimmed.slice(separator + 1).trim());
  }
  return properties;
}

function validateAndroidSigningProperties(signingPropertiesPath) {
  let contents;
  try {
    contents = readFileSync(signingPropertiesPath, 'utf8');
  } catch (error) {
    return { valid: false, reason: `could not be read (${error.code ?? 'unknown error'})` };
  }

  const properties = parseAndroidSigningProperties(contents);
  const required = ['storeFile', 'storePassword', 'keyPassword', 'keyAlias'];
  const missing = required.filter((key) => !properties.get(key));
  if (missing.length) {
    return { valid: false, reason: `is missing required entries: ${missing.join(', ')}` };
  }

  const keystorePath = resolve(dirname(signingPropertiesPath), properties.get('storeFile'));
  if (!existsSync(keystorePath)) {
    return { valid: false, reason: 'references a keystore file that does not exist' };
  }

  // Repair malformed files that contain literal "\\n" separators atomically.
  const normalized = `${[...properties].map(([key, value]) => `${key}=${value}`).join('\n')}\n`;
  if (contents.includes('\\n') && !contents.includes('\n')) {
    const temporaryPath = `${signingPropertiesPath}.tmp`;
    writeFileSync(temporaryPath, normalized, { encoding: 'utf8', mode: 0o600 });
    renameSync(temporaryPath, signingPropertiesPath);
  }

  return { valid: true, keystorePath };
}

function persistAndroidSigningPropertiesPath(signingPropertiesPath) {
  const signingProperty = `mote.android.signingProperties=${signingPropertiesPath.replace(/\\/g, '/')}`;
  writeFileSync(androidSigningProperties, `${signingProperty}\n`, 'utf8');
}

function setAndroidAttribute(xml, elementName, attributeName, value) {
  let found = false;
  const elementPattern = new RegExp(`<${elementName}\\b[^>]*>`, 'i');
  const attributePattern = new RegExp(`(\\sandroid:${attributeName}\\s*=\\s*)(["'])[^"']*\\2`, 'i');
  const updated = xml.replace(elementPattern, (tag) => {
    found = true;
    if (attributePattern.test(tag)) {
      return tag.replace(attributePattern, (_match, prefix, quote) => `${prefix}${quote}${value}${quote}`);
    }
    return `${tag.slice(0, -1)} android:${attributeName}="${value}">`;
  });
  if (!found) throw new Error(`Could not find the <${elementName}> element in the Android manifest.`);
  return updated;
}

function ensureInternetPermission(xml, comment) {
  if (/android:name=["']android\.permission\.INTERNET["']/.test(xml)) return xml;
  return xml.replace(
    /(<manifest\b[^>]*>)/i,
    `$1\n    <!-- ${comment} -->\n    <uses-permission android:name="android.permission.INTERNET" />`,
  );
}

function copyAndroidBackupRules() {
  mkdirSync(mainResources, { recursive: true });
  for (const [template, generated] of [
    [backupRulesTemplate, resolve(mainResources, 'backup_rules.xml')],
    [dataExtractionRulesTemplate, resolve(mainResources, 'data_extraction_rules.xml')],
  ]) {
    if (!existsSync(template)) throw new Error(`Missing Android backup rules template: ${template}`);
    const contents = readFileSync(template, 'utf8');
    if (!existsSync(generated) || readFileSync(generated, 'utf8') !== contents) {
      writeFileSync(generated, contents, 'utf8');
    }
  }
}

function patchAndroidManifests() {
  if (!existsSync(mainManifest)) {
    console.error('Android project is not initialized. Run `npm run tauri -- android init` first.');
    return false;
  }

  let mainXml = readFileSync(mainManifest, 'utf8')
    .replace(/\r?\n?\s*<!--\s*Online lyrics lookup[^>]*-->/gi, '')
    .replace(/\r?\n?\s*<uses-permission\s+android:name=["']android\.permission\.INTERNET["']\s*\/>/gi, '');
  mainXml = setAndroidAttribute(mainXml, 'application', 'allowBackup', 'false');
  mainXml = setAndroidAttribute(mainXml, 'application', 'fullBackupContent', '@xml/backup_rules');
  mainXml = setAndroidAttribute(mainXml, 'application', 'dataExtractionRules', '@xml/data_extraction_rules');
  if (mainXml !== readFileSync(mainManifest, 'utf8')) writeFileSync(mainManifest, mainXml, 'utf8');

  mkdirSync(dirname(debugManifest), { recursive: true });
  const previousDebugXml = existsSync(debugManifest) ? readFileSync(debugManifest, 'utf8') : '';
  let debugXml = existsSync(debugManifest)
    ? readFileSync(debugManifest, 'utf8')
    : readFileSync(debugManifestTemplate, 'utf8');
  debugXml = ensureInternetPermission(debugXml, 'The debug WebView needs access to the local Vite dev server.');
  if (debugXml !== previousDebugXml) writeFileSync(debugManifest, debugXml, 'utf8');

  try {
    copyAndroidBackupRules();
  } catch (error) {
    console.error('Could not apply the Android backup policy:', error);
    return false;
  }
  return true;
}

if (args[0] === 'android' && args[1] === 'prepare') {
  process.exitCode = patchAndroidManifests() ? 0 : 1;
} else {
  if (!existsSync(cliEntry)) {
    console.error('Tauri CLI is missing. Run `npm install` before using this command.');
    process.exitCode = 1;
  } else {
    const isAndroid = args[0] === 'android';
    const isInit = isAndroid && args[1] === 'init';
    const isAndroidReleaseBuild = isAndroid && args[1] === 'build' && !args.includes('--debug');
    const childEnv = { ...process.env };
    let shouldSpawn = true;

    if (isAndroid && !isInit && existsSync(mainManifest) && !patchAndroidManifests()) {
      process.exitCode = 1;
      shouldSpawn = false;
    }

    if (isAndroidReleaseBuild && shouldSpawn) {
      const candidates = getAndroidSigningPropertiesCandidates();
      const backupCandidates = candidates.map((candidate) => `${candidate}.bak`);
      let signingPropertiesPath;
      let signingValidation;

      for (const candidate of candidates) {
        if (!existsSync(candidate)) continue;
        const validation = validateAndroidSigningProperties(candidate);
        if (validation.valid) {
          signingPropertiesPath = candidate;
          signingValidation = validation;
          break;
        }
      }

      if (!signingPropertiesPath) {
        for (let index = 0; index < backupCandidates.length; index += 1) {
          const backupPath = backupCandidates[index];
          if (!existsSync(backupPath)) continue;
          const validation = validateAndroidSigningProperties(backupPath);
          if (!validation.valid) continue;
          signingPropertiesPath = candidates[index];
          signingValidation = validation;
          try {
            copyFileSync(backupPath, signingPropertiesPath);
            console.warn('Restored Android release signing properties from the local backup.');
            break;
          } catch (error) {
            signingPropertiesPath = undefined;
            signingValidation = undefined;
            console.error('Could not restore the local Android signing properties backup:', error);
          }
        }
      }

      signingValidation ??= { valid: false, reason: 'file was not found or did not contain a valid keystore configuration' };

      if (!signingPropertiesPath || !signingValidation.valid) {
        const attemptedPaths = [...candidates, ...backupCandidates].join('\n  - ');
        console.error(`Android release signing is not ready: ${signingValidation.reason}. Checked:\n  - ${attemptedPaths}`);
        console.error(`Keep the existing release keystore and keystore.properties together in ${resolve(projectRoot, 'src-tauri/signing')}. That folder is excluded from Git. Do not generate a new key if this app has already been installed from a signed release.`);
        process.exitCode = 1;
        shouldSpawn = false;
      } else {
        if (process.env.MOTE_ANDROID_SIGNING_PROPERTIES && signingPropertiesPath !== candidates[0]) {
          console.warn(`The configured signing path was unavailable; using the existing local signing file at ${signingPropertiesPath}.`);
        }
        childEnv.MOTE_ANDROID_SIGNING_PROPERTIES = signingPropertiesPath;
        try {
          try {
            copyFileSync(signingPropertiesPath, `${signingPropertiesPath}.bak`);
          } catch {
            console.warn('Could not create the local Android signing backup; continuing with the existing signing file.');
          }
          persistAndroidSigningPropertiesPath(signingPropertiesPath);
        } catch (error) {
          console.error('Could not persist the local Android signing path for Gradle:', error);
          process.exitCode = 1;
          shouldSpawn = false;
        }
      }
    }

    if (shouldSpawn) {
      const child = spawn(process.execPath, [cliEntry, ...args], {
        cwd: projectRoot,
        env: childEnv,
        stdio: 'inherit',
        windowsHide: true,
      });
      child.once('error', (error) => {
        console.error('Could not start the Tauri CLI:', error);
        process.exitCode = 1;
      });
      child.once('exit', (code, signal) => {
        process.exitCode = signal ? 1 : (code ?? 1);
        if (process.exitCode === 0 && isInit && !patchAndroidManifests()) process.exitCode = 1;
      });
    }
  }
}
