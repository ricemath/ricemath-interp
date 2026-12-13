import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { formatCell } from "../examples/example.ts";
import { setEngine } from "../src/engine.ts";
import { load } from "../../wasm/js/interp.js";
import { replayCell } from "./lib/formula.ts";

const root = new URL("../../", import.meta.url);
const documentPath = new URL("docs/excel.md", root);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): { text: string; line: number } {
  const start = document.indexOf(after);
  assert.ok(start >= 0, `missing marker: ${after}`);
  const fence = `\`\`\`${language}\n`;
  const opening = document.indexOf(fence, start + after.length);
  assert.ok(opening >= 0, `missing ${language} block`);
  const content = opening + fence.length;
  const closing = document.indexOf("\n```", content);
  assert.ok(closing >= 0, `unclosed ${language} block`);
  return {
    text: document.slice(content, closing) + "\n",
    line: document.slice(0, content).split("\n").length,
  };
}

function compareOutput(document: string, actual: string): void {
  const expected = block(document, "text", marker);
  const lines = expected.text.split("\n");
  const output = actual.split("\n");
  for (let index = 0; index < Math.max(lines.length, output.length); index++) {
    assert.equal(
      output[index],
      lines[index],
      `docs/excel.md line ${String(expected.line + index)}`,
    );
  }
}

await test("Given the guide, when the Node example runs, then its output and source match", async (): Promise<void> => {
  const document = await readFile(documentPath, "utf8");
  const path = process.env.RICEMATH_INTERP_WASM;
  assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", path],
    {
      cwd: root,
      encoding: "utf8",
      timeout: 10000,
    },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
  assert.equal(formatCell(1 / 3), "0.333333333333");
  assert.equal(
    block(document, "ts", marker).text,
    await readFile(new URL("excel/examples/example.ts", root), "utf8"),
  );
});

await test("Given a changed output line, when compared, then the document line is named", async (): Promise<void> => {
  const document = await readFile(documentPath, "utf8");
  const expected = block(document, "text", marker);
  const lines = expected.text.trimEnd().split("\n");
  for (let index = 0; index < lines.length; index++) {
    const changed = lines.slice();
    changed[index] = `${changed[index] ?? ""} changed`;
    const modified = document.replace(expected.text, changed.join("\n") + "\n");
    assert.throws(
      (): void => {
        compareOutput(modified, expected.text);
      },
      {
        message: new RegExp(`docs/excel\\.md line ${String(expected.line + index)}\\b`),
      },
    );
  }
  assert.throws((): void => {
    compareOutput(document, expected.text + "extra\n");
  }, /docs\/excel\.md line/);
});

await test("Given the guide, when checked, then every function and required section is present", async (): Promise<void> => {
  const document = await readFile(documentPath, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("excel/generated/functions.json", root), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  for (const { id } of metadata.functions) assert.ok(document.includes(`\`INTERP.${id}\``), id);
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  assert.match(document, /owner steps/i);
  assert.match(document, /office-addin-manifest validate/);
  assert.doesNotMatch(document, /TODO/);
  const readme = await readFile(new URL("README.md", root), "utf8");
  assert.equal(readme.split("- [Excel add-in](docs/excel.md)").length - 1, 1);
});

await test("Given the guide, when each example formula is replayed through the add-in code, then the printed result is the block after it", async (): Promise<void> => {
  const document = await readFile(documentPath, "utf8");
  const path = process.env.RICEMATH_INTERP_WASM;
  assert.ok(path, "RICEMATH_INTERP_WASM must name the wasm module");
  setEngine(await load(await readFile(path)));
  const pairs = [
    ...document.matchAll(
      /<!-- example -->\n```text\n(=INTERP[^\n]*)\n```\n\n```text\n([^\n]*)\n```/g,
    ),
  ];
  const metadata = JSON.parse(
    await readFile(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(pairs.length >= metadata.functions.length, "an example for each function");
  for (const [, formula, result] of pairs) {
    assert.equal(replayCell(formula ?? ""), result, formula);
  }
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`### ${id}\n`) || document.includes(`INTERP.${id}\``), id);
  }
});
