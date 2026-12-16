// Prints the description of a release: .github/release-notes.md, filled with
// the version, its download links and its section of CHANGELOG.md.
//
//   node .github/scripts/release-notes.mjs 1.2.3 > notes.md

import { readFileSync } from "node:fs";

const version = process.argv[2] ?? "";
if (!/^\d+\.\d+\.\d+$/.test(version)) {
  console.error("Usage: node .github/scripts/release-notes.mjs <version>, for example 1.2.3");
  process.exit(1);
}

const repo = process.env.GITHUB_REPOSITORY || "traore023/magic-todo";
const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");

// The version's section: from its "## [x.y.z]" heading to the next one.
const lines = read("CHANGELOG.md").split("\n");
const start = lines.findIndex((line) => line.startsWith(`## [${version}]`));
if (start === -1) {
  console.error(`CHANGELOG.md has no "## [${version}]" section: write it before releasing.`);
  process.exit(1);
}
const next = lines.findIndex((line, i) => i > start && line.startsWith("## ["));
const changes = lines
  .slice(start + 1, next === -1 ? undefined : next)
  .join("\n")
  .trim()
  // GitHub turns every line break of a release into a new line: wrapped list
  // items are joined back into one line.
  .replace(/\n {2,}(?=\S)/g, " ");

const fill = {
  version,
  repo,
  download: `https://github.com/${repo}/releases/download/v${version}`,
  changes,
};
process.stdout.write(read(".github/release-notes.md").replace(/\{\{(\w+)\}\}/g, (_, key) => fill[key]));
