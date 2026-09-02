/* eslint-env node */
module.exports = {
  root: true,
  env: {
    browser: true,
    es2022: true,
    node: true,
  },
  extends: [
    'eslint:recommended',
    'plugin:vue/vue3-recommended',
  ],
  parserOptions: {
    ecmaVersion: 'latest',
    sourceType: 'module',
  },
  rules: {
    // 允许 console.warn/error 用于运行时日志
    'no-console': ['warn', { allow: ['warn', 'error'] }],
    // 生产构建已通过 terser 移除 console.log，lint 阶段仅告警
    'no-unused-vars': ['warn', { argsIgnorePattern: '^_', varsIgnorePattern: '^_' }],
    'vue/multi-word-component-names': 'off',
    'vue/no-v-html': 'warn',
    // 关闭强制 attribute 顺序，避免对历史代码的大规模改动
    'vue/attributes-order': 'off',
    // 自闭合组件规则放宽
    'vue/html-self-closing': ['warn', {
      html: { void: 'always', normal: 'always', component: 'always' },
      svg: 'always',
      math: 'always',
    }],
  },
  ignorePatterns: [
    'dist/',
    'node_modules/',
    'src-tauri/',
    'playwright-report/',
    'test-results/',
    '.vite/',
    'vite.config.js',
    'uno.config.ts',
    'playwright.config.js',
  ],
};
