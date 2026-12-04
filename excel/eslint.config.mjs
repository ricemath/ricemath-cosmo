import { createRequire } from 'node:module';
import { join } from 'node:path';

const tools = process.env.RICEMATH_JS_TOOLS ?? join(process.env.HOME ?? '', '.local/share/ricemath-js-tools');
const require = createRequire(join(tools, 'node_modules', 'noop.js'));
const tseslint = require('typescript-eslint');
require('typescript');

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: ['src/**/*.ts', 'tests/**/*.ts'],
    languageOptions: {
      parserOptions: {
        projectService: { allowDefaultProject: ['tests/*.ts'] },
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      'no-warning-comments': 'error',
      '@typescript-eslint/explicit-function-return-type': 'error',
      'max-lines-per-function': ['error', 80],
      complexity: ['error', 20],
    },
  },
);
