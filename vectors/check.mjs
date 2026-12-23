// Runs every vector on the npm package.
//
//   node check.mjs            the pinned release: each case gives `expect`, or the `npm` value listed for it
//   node check.mjs <module>   another build of the package: each case gives `expect`, listed differences included
import { readFileSync, realpathSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { isDeepStrictEqual as same } from 'node:util';

export const FILES = ['business', 'person', 'banking', 'wilaya', 'format'];

/** What a build of the npm package answers, in the form of `expect`. */
export function answer(npm, { fn, args }) {
  if (!(fn in npm)) return { missing: fn };
  let result;
  try {
    result = npm[fn](...Object.values(args));
  } catch (error) {
    if (!(error instanceof npm.IdentifierError)) throw error;
    return { error: error.message };
  }
  if (!fn.startsWith('parse')) return JSON.parse(JSON.stringify({ value: result ?? null }));
  // JSON drops the parts that are undefined.
  const { input, valid, ...read } = JSON.parse(JSON.stringify(result));
  if (input !== args.text || valid === 'error' in read) {
    throw new Error(`${fn}: input or valid is off for ${JSON.stringify(args)}`);
  }
  return read;
}

export { same };

async function main(path) {
  const npm = await import(path ? pathToFileURL(resolve(path)).href : '@bakissation/houwiya');
  const faults = [];
  let listed = 0;
  for (const file of FILES) {
    const { cases } = JSON.parse(readFileSync(new URL(`${file}.json`, import.meta.url), 'utf8'));
    for (const vector of cases) {
      const got = answer(npm, vector);
      const known = !path && 'npm' in vector;
      if (known) listed += 1;
      if (known && same(got, vector.expect)) {
        faults.push(`${file}: a listed difference is gone: ${JSON.stringify(vector)}`);
      } else if (!same(got, known ? vector.npm : vector.expect)) {
        faults.push(`${file}: got ${JSON.stringify(got)} for ${JSON.stringify(vector)}`);
      }
    }
    console.log(`${file}: ${cases.length} cases`);
  }
  for (const fault of faults) console.error(fault);
  console.log(`${listed} listed differences, ${faults.length} faults`);
  process.exitCode = faults.length === 0 ? 0 : 1;
}

if (process.argv[1] && realpathSync(process.argv[1]) === fileURLToPath(import.meta.url)) await main(process.argv[2]);
