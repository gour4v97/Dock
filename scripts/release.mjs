// Used by .github/workflows/release.yml. See docs/RELEASING.md.
//
//   node scripts/release.mjs check v1.2.3     before building: is everything in place?
//   node scripts/release.mjs manifest v1.2.3  after building: write latest.json and notes.md
import { createHash, createPublicKey, verify } from 'node:crypto';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { notesFor } from '../src/lib/changelog.js';

const ROOT = resolve(import.meta.dirname, '..');
const BUNDLE = join(ROOT, 'src-tauri/target/release/bundle/nsis');

const [command, tag = ''] = process.argv.slice(2);
const conf = JSON.parse(readFileSync(join(ROOT, 'src-tauri/tauri.conf.json'), 'utf8'));
const pubkey = conf.plugins.updater.pubkey;
const notes = notesFor(readFileSync(join(ROOT, 'CHANGELOG.md'), 'utf8'), conf.version);

function fail(...problems) {
  for (const problem of problems) console.error(`error: ${problem}`);
  process.exit(1);
}

/** Tauri stores minisign keys and signatures as base64 of the whole minisign file. */
function minisignLines(base64) {
  return Buffer.from(base64, 'base64').toString('utf8').split(/\r?\n/);
}

/** Throws unless `signature` is a valid signature of `data` by our public key. */
function checkSignature(data, signature) {
  const key = Buffer.from(minisignLines(pubkey)[1] ?? '', 'base64');
  const [, line = '', comment = '', globalLine = ''] = minisignLines(signature);
  const sig = Buffer.from(line, 'base64');
  if (key.length !== 42) throw new Error('the pubkey in tauri.conf.json is not a public key');
  if (sig.length !== 74) throw new Error('the .sig file is not a signature');
  if (!key.subarray(2, 10).equals(sig.subarray(2, 10))) {
    throw new Error('TAURI_SIGNING_PRIVATE_KEY does not belong to the pubkey in tauri.conf.json');
  }
  const publicKey = createPublicKey({
    key: { kty: 'OKP', crv: 'Ed25519', x: key.subarray(10).toString('base64url') },
    format: 'jwk'
  });
  // 'ED' signs the BLAKE2b hash of the file, the older 'Ed' the file itself.
  const hashed = sig.subarray(0, 2).toString() === 'ED';
  const signed = hashed ? createHash('blake2b512').update(data).digest() : data;
  const trusted = Buffer.from(comment.replace(/^trusted comment: /, ''));
  if (
    !verify(null, signed, publicKey, sig.subarray(10)) ||
    !verify(
      null,
      Buffer.concat([sig.subarray(10), trusted]),
      publicKey,
      Buffer.from(globalLine, 'base64')
    )
  ) {
    throw new Error('the signature does not match the installer');
  }
}

function check() {
  const problems = [];
  if (tag !== `v${conf.version}`) {
    problems.push(`the tag is ${tag}, but tauri.conf.json has version ${conf.version}`);
  }
  if (!notes) problems.push(`CHANGELOG.md has no "## ${conf.version}" section`);
  // Copies installed without a key can never update themselves, so don't publish any.
  if (!pubkey) problems.push('the updater pubkey in tauri.conf.json is empty');
  if (!process.env.TAURI_SIGNING_PRIVATE_KEY) {
    problems.push('the TAURI_SIGNING_PRIVATE_KEY secret is not set');
  }
  if (problems.length) fail(...problems, 'see docs/RELEASING.md');
  console.log(`Ready to release ${tag}`);
}

function manifest() {
  // The build cache can still hold an older version's installer.
  const installers = readdirSync(BUNDLE).filter((name) =>
    name.endsWith(`_${conf.version}_x64-setup.exe`)
  );
  if (installers.length !== 1) {
    fail(`expected one ${conf.version} installer in ${BUNDLE}, found ${installers.length}`);
  }
  const [installer] = installers;
  const signature = readFileSync(join(BUNDLE, `${installer}.sig`), 'utf8').trim();
  try {
    checkSignature(readFileSync(join(BUNDLE, installer)), signature);
  } catch (error) {
    fail(error.message);
  }

  // GitHub replaces spaces in the names of uploaded files.
  const asset = encodeURIComponent(installer.replaceAll(' ', '.'));
  const latest = {
    version: conf.version,
    notes,
    pub_date: new Date().toISOString(),
    platforms: {
      'windows-x86_64': {
        signature,
        url: `https://github.com/${process.env.GITHUB_REPOSITORY}/releases/download/${tag}/${asset}`
      }
    }
  };
  writeFileSync(join(BUNDLE, 'latest.json'), `${JSON.stringify(latest, null, 2)}\n`);
  writeFileSync(join(BUNDLE, 'notes.md'), `${notes}\n`);
  console.log(`Signature is valid. Wrote latest.json for ${installer}`);
}

if (command === 'check') check();
else if (command === 'manifest') manifest();
else fail('usage: release.mjs check|manifest <tag>');
