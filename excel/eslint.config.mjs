import { createRequire } from "node:module";
import { join } from "node:path";

const tools =
  process.env.RICEMATH_JS_TOOLS ?? join(process.env.HOME ?? "", ".local/share/ricemath-js-tools");
const require = createRequire(join(tools, "node_modules", "noop.js"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = import.meta.dirname;
const config = ts.readConfigFile(join(root, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
const program = ts.createProgram(
  [...parsed.fileNames, ...ts.sys.readDirectory(join(root, "tests"), [".ts"])],
  {
    ...parsed.options,
    types: ["node"],
    typeRoots: [join(tools, "node_modules", "@types")],
  },
);

export default tseslint.config(
  {
    files: ["excel/src/**/*.ts", "excel/tests/**/*.ts"],
    extends: [...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked],
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: root,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
