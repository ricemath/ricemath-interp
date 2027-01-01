import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(join(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type, id) {
  const matrix = type === "Range" || type.endsWith("[][]");
  const base = matrix ? (type === "Range" ? "number" : type.slice(0, -4)) : type;
  if (!["number", "string", "boolean"].includes(base)) fail(`${id}: unsupported type ${type}`);
  return { type: base, dimensionality: matrix ? "matrix" : "scalar" };
}
function metadata(check) {
  const functions = [];
  for (const file of readdirSync(join(root, "excel/src"))
    .sort()
    .filter((f) => f.endsWith(".ts"))) {
    const source = read(`excel/src/${file}`);
    const blocks = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([\s\S]*?)\):\s*([\w\[\]]+)/g;
    for (const [, doc, name, signature, result] of source.matchAll(blocks)) {
      const text = doc.replace(/^\s*\* ?/gm, "").trim();
      const id = /@customfunction\s+(\w+)/.exec(text)?.[1];
      if (!id) continue;
      const description = text.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = signature
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const parsed = /^(\w+)(?:\s*:\s*([\w\[\]]+))?(?:\s*=\s*(\d+))?$/.exec(p);
          if (!parsed) fail(`${id}: unsupported parameter ${p}`);
          const [, param, type, value] = parsed;
          const description = new RegExp(`@param\\s+${param}\\b([^@]*)`).exec(text)?.[1].trim();
          if (!description) fail(`${id}: missing @param ${param} text`);
          return {
            name: param,
            description,
            ...shape(type ?? (value ? "number" : ""), id),
            ...(value !== undefined ? { optional: true } : {}),
          };
        });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(result, name) });
    }
  }
  const generated = JSON.stringify({ functions }, null, 2) + "\n";
  const path = "excel/generated/functions.json";
  if (check) {
    const actual = existsSync(join(root, path)) ? read(path).split("\n") : [];
    const lines = generated.split("\n");
    const index = Array.from({ length: Math.max(lines.length, actual.length) }, (_, i) => i).find(
      (i) => lines[i] !== actual[i],
    );
    if (index !== undefined) {
      const prefix = lines.slice(0, index + 1).join("\n");
      fail(
        `${[...prefix.matchAll(/"id": "(\w+)"/g)].at(-1)?.[1] ?? "metadata"}: first difference at line ${index + 1}`,
      );
    }
  } else {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), generated);
  }
}
// Validate the deliberately small XML subset used by this manifest, without a dependency.
function xml(text) {
  const stack = [];
  let roots = 0;
  const clean = text.replace(/<!--[\s\S]*?-->/g, "").replace(/^<\?xml[^?]*\?>\s*/, "");
  for (const token of clean.match(/<[^>]*>|[^<]+/g) ?? []) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Malformed XML text");
      continue;
    }
    const tag =
      /^<(\/?)([A-Za-z_:][\w:.-]*)((?:\s+[A-Za-z_:][\w:.-]*\s*=\s*"[^"<>]*")*)\s*(\/?)>$/.exec(
        token,
      );
    if (!tag) fail(`Malformed XML: ${token}`);
    const [, closing, name, attributes, empty] = tag;
    if (closing) {
      if (attributes || empty || stack.pop() !== name) fail(`Malformed XML closing ${name}`);
    } else {
      const names = [...attributes.matchAll(/([\w:.-]+)\s*=/g)].map((m) => m[1]);
      if (new Set(names).size !== names.length) fail("Duplicate XML attribute");
      if (!stack.length) roots++;
      if (!empty) stack.push(name);
    }
  }
  if (stack.length || roots !== 1 || clean.endsWith("<")) fail("Malformed XML document");
  return clean;
}
const assets = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/src/register.js": "excel/src/register.ts",
  "excel/generated/functions.json": "excel/generated/functions.json",
};
function manifest() {
  const text = xml(read("excel/manifest.xml"));
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(text))
    fail("Manifest Id must be a GUID");
  if (
    !text.includes('<Namespace resid="Functions.Namespace"/>') ||
    !text.includes('<bt:String id="Functions.Namespace" DefaultValue="INTERP"')
  )
    fail("Manifest namespace must be INTERP");
  const version = JSON.parse(read("excel/package.json")).version + ".0";
  if (!text.includes(`<Version>${version}</Version>`))
    fail("Manifest version differs from package.json");
  const urls = [...text.matchAll(/<(?:bt:Url|SourceLocation)\b[^>]*DefaultValue="([^"]+)"/g)].map(
    (m) => m[1],
  );
  for (const value of urls) {
    const url = new URL(value);
    const path = url.pathname.slice(1);
    if (
      url.origin !== "https://localhost:3000" ||
      !assets[path] ||
      !existsSync(join(root, assets[path]))
    )
      fail(`Manifest resource missing: ${value}`);
  }
  const ids = new Set([...text.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const [, id] of text.matchAll(/\bresid="([^"]+)"/g))
    if (!ids.has(id)) fail(`Manifest resource missing: ${id}`);
  for (const path of Object.keys(assets))
    if (!urls.some((url) => new URL(url).pathname === `/${path}`))
      fail(`Manifest resource missing: ${path}`);
}
function build(out) {
  metadata(true);
  manifest();
  const dest = resolve(out);
  execFileSync(
    "tsc",
    ["-p", join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  const copy = (source, target = source) => {
    mkdirSync(dirname(join(dest, target)), { recursive: true });
    cpSync(join(root, source), join(dest, target));
  };
  for (const path of [
    "wasm/js/interp.js",
    "wasm/js/number-forms.js",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(path);
  const wasm = "target/wasm/ricemath_interp_wasm.wasm";
  if (existsSync(join(root, wasm))) copy(wasm, "excel/src/ricemath_interp_wasm.wasm");
  else console.log("SKIPPED: ricemath_interp_wasm.wasm is not built");
}
try {
  const [command, argument, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Too many arguments");
  if (command === "functions-json" && (!argument || argument === "--check"))
    metadata(argument === "--check");
  else if (command === "check-manifest" && !argument) manifest();
  else if (command === "build" && argument) build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
