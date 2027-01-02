const loopSel =
  ':matches(ForStatement,ForInStatement,ForOfStatement,WhileStatement,DoWhileStatement)';

export default [
  {
    ignores: [
      '**/node_modules/**',
      '**/dist/**',
      '**/target/**',
      'misc-docs/**',
    ],
  },
  {
    files: ['**/*.{js,mjs,cjs,jsx,ts,tsx}'],
    rules: {
      'complexity': ['error', 12],
      'max-depth': ['error', 4],
      'max-lines': ['error', { max: 600, skipBlankLines: true }],
      'max-lines-per-function': ['error', { max: 80, skipBlankLines: true }],
      'max-params': ['error', 6],
      'max-nested-callbacks': ['error', 3],
      'no-eval': 'error',
      'no-implied-eval': 'error',
      'no-new-func': 'error',
      'no-console': 'error',
      'no-var': 'error',
      'prefer-const': 'error',
      'eqeqeq': ['error', 'always'],
      'no-nested-ternary': 'error',
      'no-inline-comments': 'error',
      'no-warning-comments': [
        'error',
        { terms: ['todo', 'fixme', 'hack', 'xxx'], location: 'anywhere' },
      ],
      'no-restricted-syntax': [
        'error',
        {
          selector: `${loopSel} ${loopSel} ${loopSel}`,
          message: 'Loop nesting depth exceeds 2.',
        },
      ],
    },
  },
];
