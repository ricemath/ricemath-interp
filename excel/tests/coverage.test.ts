import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const helpers = [
  "aaa_work_len",
  "bspline_work_len",
  "rbf_coef_len",
  "rbf_tail_len",
  "rbf_work_len",
  "smoothing_spline_work_len",
  "tricubic_slopes_len",
];

await test("Given worksheet-owned buffers, when coverage is checked, then each length helper has a technical exclusion", async (): Promise<void> => {
  const coverage = await readFile(new URL("docs/language-coverage.md", root), "utf8");
  const readme = await readFile(new URL("excel/README.md", root), "utf8");
  const gaps = await readFile(new URL("tools/language_gaps/excel.txt", root), "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  const rows = coverage
    .split("\n")
    .filter((line): boolean => line.startsWith("| excel |"))
    .map((line): string[] => line.split("|").map((cell): string => cell.trim()));
  for (const name of helpers) {
    const matches = rows.filter((cells): boolean => cells[2] === `\`${name}\``);
    assert.equal(matches.length, 1, name);
    assert.match(matches[0]?.[3] ?? "", /buffer/i, name);
    assert.doesNotMatch(matches[0]?.[3] ?? "", /later|not yet|to do/i, name);
    assert.ok(readme.includes(`\`${name}\``), name);
    assert.ok(!gaps.split("\n").includes(name), name);
    assert.ok(!metadata.functions.some(({ id }): boolean => id === name.toUpperCase()), name);
  }
});
