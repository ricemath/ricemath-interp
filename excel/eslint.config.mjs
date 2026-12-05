import { createRequire } from "node:module";
import { homedir } from "node:os";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const prefix = process.env.RICEMATH_JS_TOOLS ?? resolve(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(resolve(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = fileURLToPath(new URL(".", import.meta.url));
const program = ts.createProgram({
  rootNames: ts.sys.readDirectory(root, [".ts"], undefined, ["src/**/*.ts", "tests/**/*.ts"]),
  options: {
    ...ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile).config.compilerOptions,
    ...ts.parseJsonConfigFileContent(
      ts.readConfigFile(resolve(root, "tsconfig.json"), ts.sys.readFile).config,
      ts.sys,
      root,
    ).options,
    types: ["node"],
    typeRoots: [resolve(prefix, "node_modules/@types")],
  },
});
export default tseslint.config({
  files: ["**/*.ts"],
  extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
  languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
  rules: {
    "no-warning-comments": "error",
    "@typescript-eslint/explicit-function-return-type": "error",
    "max-lines-per-function": ["error", 80],
    complexity: ["error", 20],
  },
});
