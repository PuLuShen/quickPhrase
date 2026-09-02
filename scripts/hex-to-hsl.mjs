/**
 * hex → HSL 转换工具（完整版）
 * 生成 themes.css 所需的全部 HSL 变量值，使 HSL 成为唯一真相源
 */
function hexToHsl(hex) {
  hex = hex.replace('#', '')
  if (hex.length === 3) {
    hex = hex.split('').map(c => c + c).join('')
  }
  const r = parseInt(hex.substring(0, 2), 16) / 255
  const g = parseInt(hex.substring(2, 4), 16) / 255
  const b = parseInt(hex.substring(4, 6), 16) / 255
  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  let h, s, l = (max + min) / 2
  if (max === min) {
    h = s = 0
  } else {
    const d = max - min
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min)
    switch (max) {
      case r: h = (g - b) / d + (g < b ? 6 : 0); break
      case g: h = (b - r) / d + 2; break
      case b: h = (r - g) / d + 4; break
    }
    h /= 6
  }
  return `${Math.round(h * 360)} ${Math.round(s * 100)}% ${Math.round(l * 100)}%`
}

/**
 * 每个主题的完整 hex 变量值（从 themes.css 提取）
 * 包含所有需要转换为 HSL 的颜色变量
 */
const themes = {
  ':root': {
    '--bg-color': '#f8fafc',
    '--fg-color': '#1e293b',
    '--accent-color': '#3b82f6',
    '--accent-color-hover': '#2563eb',
    '--accent-color-light': '#dbeafe',
    '--button-bg': '#ffffff',
    '--button-fg': '#475569',
    '--button-active-color': '#3b82f6',
    '--list-bg': '#ffffff',
    '--list-fg': '#334155',
    '--select-bg': '#dbeafe',
    '--select-fg': '#1e40af',
    '--border-color': '#e2e8f0',
    '--border-color-light': '#f1f5f9',
    '--hover-color': '#f1f5f9',
    '--hover-color-strong': '#e2e8f0',
    '--text-primary': '#1e293b',
    '--text-secondary': '#475569',
    '--text-muted': '#64748b',
    '--danger-color': '#f56c6c',
    '--danger-color-hover': '#f78989',
    '--danger-color-light': '#fef0f0',
    '--success-color': '#22c55e',
    '--success-color-light': '#dcfce7',
    '--warning-color': '#f59e0b',
    '--warning-color-light': '#fef3c7',
    '--switch-on': '#3b82f6',
  },
  'theme-dark': {
    '--bg-color': '#0f172a',
    '--fg-color': '#f8fafc',
    '--accent-color': '#60a5fa',
    '--accent-color-hover': '#3b82f6',
    '--accent-color-light': '#1e3a8a',
    '--button-bg': '#1e293b',
    '--button-fg': '#cbd5e1',
    '--button-active-color': '#60a5fa',
    '--list-bg': '#1e293b',
    '--list-fg': '#e2e8f0',
    '--select-bg': '#1e40af',
    '--select-fg': '#ffffff',
    '--border-color': '#334155',
    '--border-color-light': '#475569',
    '--hover-color': '#334155',
    '--hover-color-strong': '#475569',
    '--text-primary': '#f8fafc',
    '--text-secondary': '#e2e8f0',
    '--text-muted': '#94a3b8',
    '--danger-color': '#f56c6c',
    '--danger-color-hover': '#f78989',
    '--danger-color-light': '#2a1f1f',
    '--success-color': '#4ade80',
    '--success-color-light': '#052e16',
    '--warning-color': '#fbbf24',
    '--warning-color-light': '#422006',
    '--switch-on': '#60a5fa',
  },
  'theme-olive': {
    '--bg-color': '#f2f0e8',
    '--fg-color': '#2a3020',
    '--accent-color': '#8A9A5B',
    '--accent-color-hover': '#758a4a',
    '--accent-color-light': '#eef2e0',
    '--button-bg': '#ffffff',
    '--button-fg': '#5a6048',
    '--button-active-color': '#8A9A5B',
    '--list-bg': '#ffffff',
    '--list-fg': '#353e28',
    '--select-bg': '#eef2e0',
    '--select-fg': '#4a5830',
    '--border-color': '#dddcc8',
    '--border-color-light': '#ebead8',
    '--hover-color': '#ebead8',
    '--hover-color-strong': '#dddcc8',
    '--text-primary': '#2a3020',
    '--text-secondary': '#5a6048',
    '--text-muted': '#788068',
    '--danger-color': '#C46A5A',
    '--danger-color-hover': '#b55a48',
    '--danger-color-light': '#f8ece8',
    '--success-color': '#6b8e23',
    '--success-color-light': '#f0f5e0',
    '--warning-color': '#d97706',
    '--warning-color-light': '#fef3c7',
    '--switch-on': '#8A9A5B',
  },
  'theme-archive': {
    '--bg-color': '#efebe5',
    '--fg-color': '#322a24',
    '--accent-color': '#5A4A42',
    '--accent-color-hover': '#4a3c36',
    '--accent-color-light': '#e8dfd0',
    '--button-bg': '#faf6f0',
    '--button-fg': '#5a5046',
    '--button-active-color': '#5A4A42',
    '--list-bg': '#faf6f0',
    '--list-fg': '#3e342c',
    '--select-bg': '#e8dfd0',
    '--select-fg': '#4a3c32',
    '--border-color': '#d8cec0',
    '--border-color-light': '#e8e0d4',
    '--hover-color': '#e8e0d4',
    '--hover-color-strong': '#d8cec0',
    '--text-primary': '#322a24',
    '--text-secondary': '#5a5046',
    '--text-muted': '#7a6e62',
    '--danger-color': '#b86854',
    '--danger-color-hover': '#c87864',
    '--danger-color-light': '#f5e8e4',
    '--success-color': '#6b8e4e',
    '--success-color-light': '#f0f5e8',
    '--warning-color': '#d97706',
    '--warning-color-light': '#fef3c7',
    '--switch-on': '#8B6F47',
  },
  'theme-mineral': {
    '--bg-color': '#edeced',
    '--fg-color': '#2a3038',
    '--accent-color': '#6C7A89',
    '--accent-color-hover': '#5a6775',
    '--accent-color-light': '#e2e4e8',
    '--button-bg': '#f8f7f6',
    '--button-fg': '#5a6068',
    '--button-active-color': '#6C7A89',
    '--list-bg': '#f8f7f6',
    '--list-fg': '#383e46',
    '--select-bg': '#e2e4e8',
    '--select-fg': '#4a5664',
    '--border-color': '#cccdd0',
    '--border-color-light': '#e0e1e4',
    '--hover-color': '#e0e1e4',
    '--hover-color-strong': '#cccdd0',
    '--text-primary': '#2a3038',
    '--text-secondary': '#5a6068',
    '--text-muted': '#6e7680',
    '--danger-color': '#B87A5A',
    '--danger-color-hover': '#c88a6a',
    '--danger-color-light': '#f5eee8',
    '--success-color': '#5a8a5a',
    '--success-color-light': '#e8f0e8',
    '--warning-color': '#d97706',
    '--warning-color-light': '#fef3c7',
    '--switch-on': '#4A90D9',
  },
  'theme-aurora': {
    '--bg-color': '#f0ecf8',
    '--fg-color': '#2a2040',
    '--accent-color': '#8C7AE6',
    '--accent-color-hover': '#7664d8',
    '--accent-color-light': '#ede8fa',
    '--button-bg': '#ffffff',
    '--button-fg': '#5a4a78',
    '--button-active-color': '#8C7AE6',
    '--list-bg': '#ffffff',
    '--list-fg': '#3a2a58',
    '--select-bg': '#ede8fa',
    '--select-fg': '#5a3a96',
    '--border-color': '#d8d0ea',
    '--border-color-light': '#eae4f4',
    '--hover-color': '#eae4f4',
    '--hover-color-strong': '#d8d0ea',
    '--text-primary': '#2a2040',
    '--text-secondary': '#5a4a78',
    '--text-muted': '#7a6a98',
    '--danger-color': '#d97860',
    '--danger-color-hover': '#e88870',
    '--danger-color-light': '#f8eae6',
    '--success-color': '#7c5fd9',
    '--success-color-light': '#ede8fa',
    '--warning-color': '#f59e0b',
    '--warning-color-light': '#fef3c7',
    '--switch-on': '#8C7AE6',
  },
  'theme-motel': {
    '--bg-color': '#f0ecdf',
    '--fg-color': '#2a2820',
    '--accent-color': '#6A7BA2',
    '--accent-color-hover': '#5a6a92',
    '--accent-color-light': '#e0e8f0',
    '--button-bg': '#fdfaf2',
    '--button-fg': '#5a5848',
    '--button-active-color': '#6A7BA2',
    '--list-bg': '#fdfaf2',
    '--list-fg': '#3a382e',
    '--select-bg': '#e0e8f0',
    '--select-fg': '#4a5a82',
    '--border-color': '#d4d0c0',
    '--border-color-light': '#e4e0d2',
    '--hover-color': '#e4e0d2',
    '--hover-color-strong': '#d4d0c0',
    '--text-primary': '#2a2820',
    '--text-secondary': '#5a5848',
    '--text-muted': '#7a7868',
    '--danger-color': '#D9734E',
    '--danger-color-hover': '#e9835e',
    '--danger-color-light': '#f8eeea',
    '--success-color': '#6a8a4a',
    '--success-color-light': '#f0f5e0',
    '--warning-color': '#d97706',
    '--warning-color-light': '#fef3c7',
    '--switch-on': '#4A7BC8',
  },
}

/**
 * hex 变量 → HSL 变量映射表
 * 定义每个 hex 变量对应的 HSL 变量名
 */
const hexToHslMap = {
  '--bg-color': '--background',
  '--fg-color': '--foreground',
  '--accent-color': '--primary',
  '--accent-color-hover': '--primary-hover',
  '--accent-color-light': '--accent-soft',
  '--button-bg': '--card',
  '--button-fg': '--secondary-foreground',
  '--button-active-color': '--primary',
  '--list-bg': '--popover',
  '--list-fg': '--popover-foreground',
  '--select-bg': '--accent-soft',
  '--select-fg': '--accent-soft-foreground',
  '--border-color': '--border',
  '--border-color-light': '--border-light',
  '--hover-color': '--muted',
  '--hover-color-strong': '--accent',
  '--text-primary': '--foreground',
  '--text-secondary': '--secondary-text',
  '--text-muted': '--muted-foreground',
  '--danger-color': '--destructive',
  '--danger-color-hover': '--destructive-hover',
  '--danger-color-light': '--destructive-soft',
  '--success-color': '--success',
  '--success-color-light': '--success-soft',
  '--warning-color': '--warning',
  '--warning-color-light': '--warning-soft',
  '--switch-on': '--primary',
}

// 输出每个主题的 HSL 变量值
for (const [themeName, hexVars] of Object.entries(themes)) {
  console.log(`\n=== ${themeName} ===`)
  const seen = new Set()
  for (const [hexVar, hslVar] of Object.entries(hexToHslMap)) {
    if (seen.has(hslVar)) continue // 跳过已输出的 HSL 变量（多对一映射）
    seen.add(hslVar)
    const hexValue = hexVars[hexVar]
    if (hexValue) {
      const hslValue = hexToHsl(hexValue)
      console.log(`  ${hslVar}: ${hslValue};  /* ${hexVar}: ${hexValue} */`)
    }
  }
}
