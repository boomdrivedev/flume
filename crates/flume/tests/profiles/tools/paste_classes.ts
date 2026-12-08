// The escape Claude Code puts on a prompt's text, read from the release's
// own program: `bun paste_classes.ts <program>` prints, as JSON, the
// pattern the release builds for its paste tag, its shape with each
// character class numbered, and each class as the code points it matches
// under the pattern's own flags, in ranges. The release ships as one Bun
// program whose modules are its sources, each as written; this finds the
// module that escapes a prompt, writes it and the modules it imports to a
// scratch folder, and runs the release's own builder there. flume's
// `paste` module holds the same classes, and the tools layer's
// claude_words test holds them to this.

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const program = process.argv[2];
if (!program) {
  throw new Error("usage: bun paste_classes.ts <program>");
}
const bytes = readFileSync(program);
const header = Buffer.from("// @bun @bytecode\n");

// Every module's source: from its header to the NUL after it.
const sources: string[] = [];
for (let at = bytes.indexOf(header); at !== -1; at = bytes.indexOf(header, at + 1)) {
  const end = bytes.indexOf(0, at);
  sources.push(bytes.subarray(at, end === -1 ? undefined : end).toString());
}

const names = (list: string, side: 0 | 1): string[] =>
  list
    .split(",")
    .map((name) => name.trim())
    .filter((name) => name !== "")
    .map((name) => {
      const parts = name.split(" as ");
      return (side === 0 ? parts[0] : parts[parts.length - 1]).trim();
    });

// What each module exports, and what each path is imported for.
const exported = sources.map((source) => {
  const found = [...source.matchAll(/export\{([^}]*)\};?\s*$/g)];
  return new Set(found.length > 0 ? names(found[found.length - 1][1], 1) : []);
});
const imports = /import\{([^}]*)\}from"\/\$bunfs\/root\/([^"]+)"/g;
const wanted = new Map<string, Set<string>>();
for (const source of sources) {
  for (const [, list, path] of source.matchAll(imports)) {
    const need = wanted.get(path) ?? new Set<string>();
    for (const name of names(list, 0)) {
      need.add(name);
    }
    wanted.set(path, need);
  }
}

// A path is the one module that exports every name imported from it.
const module = (path: string): string => {
  const need = [...(wanted.get(path) ?? [])];
  const found = exported.flatMap((names, at) =>
    need.every((name) => names.has(name)) ? [at] : [],
  );
  if (found.length !== 1) {
    throw new Error(`${path}: ${found.length} modules export what it gives`);
  }
  return sources[found[0]];
};

// The escape: a function that replaces its pattern, built once for the
// paste tag's name, with an open bracket and a backslash.
const escaping =
  /function [\w$]+\(e\)\{return ([\w$]+)\?\?=([\w$]+)\(\[[\w$]+\]\),e\.replace\(\1,"<\\\\"\)\}/;
const holder = sources.find((source) => escaping.test(source));
if (!holder) {
  throw new Error(`${program}: no module escapes a prompt`);
}
const builderName = holder.match(escaping)?.[2] ?? "";
const builderImport = [...holder.matchAll(imports)].find(([, list]) =>
  names(list, 1).includes(builderName),
);
if (!builderImport) {
  throw new Error(`${program}: the escape's builder is imported from nowhere`);
}
const builderPath = builderImport[2];
const builderExport = names(builderImport[1], 0)[names(builderImport[1], 1).indexOf(builderName)];

// The builder's module and those it imports, written where Bun can run them.
const scratch = mkdtempSync(join(tmpdir(), "flume-paste-"));
try {
  const written = new Set<string>();
  const pending = [builderPath];
  while (pending.length > 0) {
    const path = pending.pop() ?? "";
    if (written.has(path)) {
      continue;
    }
    written.add(path);
    const source = module(path);
    for (const [, , next] of source.matchAll(imports)) {
      pending.push(next);
    }
    for (const [, next] of source.matchAll(/from"\/\$bunfs\/root\/([^"]+)"/g)) {
      pending.push(next);
    }
    writeFileSync(
      join(scratch, path.replace(/\.js$/, ".mjs")),
      source.replaceAll('"/$bunfs/root/', '"./').replaceAll('.js"', '.mjs"'),
    );
  }
  const built = await import(join(scratch, builderPath.replace(/\.js$/, ".mjs")));
  const pattern: RegExp = built[builderExport](["pasted_content"]);

  // The pattern's character classes in order, and its shape with each
  // class written as its number.
  const classes: string[] = [];
  let shape = "";
  const source = pattern.source;
  for (let at = 0; at < source.length; at++) {
    if (source[at] === "\\") {
      shape += source.slice(at, at + 2);
      at++;
      continue;
    }
    if (source[at] !== "[") {
      shape += source[at];
      continue;
    }
    let end = at + 1;
    while (source[end] !== "]") {
      end += source[end] === "\\" ? 2 : 1;
    }
    shape += `«${classes.length}»`;
    classes.push(source.slice(at, end + 1));
    at = end;
  }

  // Each class as the code points it matches under the pattern's flags.
  const flags = pattern.flags.replace("g", "");
  const ranges = classes.map((text) => {
    const one = new RegExp(`^${text}$`, flags);
    const found: [number, number][] = [];
    let start = -1;
    for (let point = 0; point <= 0x110000; point++) {
      const surrogate = point >= 0xd800 && point <= 0xdfff;
      const inside = point < 0x110000 && !surrogate && one.test(String.fromCodePoint(point));
      if (inside && start < 0) {
        start = point;
      } else if (!inside && start >= 0 && !surrogate) {
        found.push([start, point - 1]);
        start = -1;
      }
    }
    return found;
  });
  console.log(JSON.stringify({ flags: pattern.flags, shape, classes: ranges }));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
