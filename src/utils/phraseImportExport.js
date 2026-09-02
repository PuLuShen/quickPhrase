/**
 * 短语导入导出工具
 *
 * TODO(i18n): CSV 表头（如"名称/内容/类型/分类/隐藏"）和错误消息为硬编码中文。
 * 后续应依赖 i18n 在 util 中调用 t() 翻译，改造时需注意 CSV 表头需保持与导入解析逻辑一致。
 */

import { isTauri } from './env.js'
import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import { summarizeError } from './logPrivacy.js'

export function generatePhraseId() {
  return `phrase_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`
}

/**
 * 生成默认导出文件名（包含时分秒，保持唯一性）
 * @param {string} extension - 文件扩展名（不含点，如 'json'、'csv'）
 * @returns {string} 格式为 quick_phrase_export_YYYYMMDD_HHmmss.ext
 */
function generateDefaultFilename(extension) {
  const now = new Date()
  const pad = (n) => String(n).padStart(2, '0')
  const dateStr = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}`
  const timeStr = `${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`
  return `quick_phrase_export_${dateStr}_${timeStr}.${extension}`
}

/**
 * 通过 Tauri dialog 弹出保存对话框，让用户选择保存路径并可修改文件名
 * @param {string} defaultFilename - 默认文件名
 * @param {Array<{name: string, extensions: string[]}>} filters - 文件过滤器
 * @param {string} defaultDir - 默认目录路径（可选，用于备份路径）
 * @returns {Promise<string|null>} 用户选择的文件路径，取消时返回 null
 */
async function chooseSavePath(defaultFilename, filters, defaultDir) {
  if (!isTauri) return null
  try {
    const defaultPath = defaultDir
      ? `${defaultDir}/${defaultFilename}`
      : defaultFilename
    const filePath = await save({
      defaultPath,
      filters
    })
    return filePath
  } catch (error) {
    console.error('保存对话框错误:', summarizeError(error))
    return null
  }
}

/**
 * 通过 Tauri dialog 弹出打开文件对话框
 * @param {Array<{name: string, extensions: string[]}>} filters - 文件过滤器
 * @param {string} defaultDir - 默认目录路径（可选）
 * @returns {Promise<string|null>} 用户选择的文件路径，取消时返回 null
 */
export async function chooseOpenPath(filters, defaultDir) {
  if (!isTauri) return null
  try {
    const filePath = await open({
      multiple: false,
      filters,
      defaultPath: defaultDir || undefined,
    })
    return filePath
  } catch (error) {
    console.error('打开文件对话框错误:', summarizeError(error))
    return null
  }
}

/**
 * 通过后端命令写入文本文件（导出 JSON/CSV 使用）
 * 说明：方案A 已将从前端 plugin-fs 写文件改为后端命令，
 * 使 capabilities 可以安全收紧 fs 权限。
 * @param {string} filePath - 文件路径
 * @param {string} content - 文件内容
 * @returns {Promise<boolean>} 是否写入成功
 */
async function writeFile(filePath, content) {
  if (!isTauri) return false
  try {
    return await invoke('write_text_file', { path: filePath, content })
  } catch (error) {
    console.error('写入文件错误:', summarizeError(error))
    return false
  }
}

/**
 * Export phrases and categories to JSON format
 * Tauri 环境下弹出保存对话框让用户选择路径，非 Tauri 环境回退到浏览器下载方式
 * @param {Array} categories - 分类数组
 * @param {Array} phrases - 短语数组
 * @param {string} defaultDir - 默认目录路径（可选，用于备份路径）
 * @returns {Promise<{success: boolean, cancelled?: boolean}>}
 */
export async function exportToJson(categories, phrases, defaultDir) {
  const data = {
    version: '1.0',
    exportDate: new Date().toISOString(),
    categories: categories.map(c => ({
      id: c.id,
      name: c.name
    })),
    phrases: phrases.map(p => ({
      id: p.id,
      name: p.name,
      content: p.content,
      category_ids: p.category_ids || (p.category_id ? [p.category_id] : []),
      type: p.type || 'text',
      hidden: p.hidden || false,
      default_output_index: p.default_output_index ?? null,
      after_execute_phrase_id: p.after_execute_phrase_id ?? null,
      after_execute_delay: p.after_execute_delay ?? null,
      shortcut: p.shortcut ?? null,
      is_basic_mode: p.is_basic_mode ?? null
    }))
  }

  const jsonStr = JSON.stringify(data, null, 2)
  const defaultFilename = generateDefaultFilename('json')

  if (isTauri) {
    const filePath = await chooseSavePath(defaultFilename, [
      { name: 'JSON', extensions: ['json'] }
    ], defaultDir)
    if (!filePath) return { success: false, cancelled: true }

    // 确保文件扩展名是 .json
    const finalPath = filePath.endsWith('.json') ? filePath : filePath + '.json'
    const success = await writeFile(finalPath, jsonStr)
    return { success, cancelled: false }
  }

  // 非 Tauri 环境回退到浏览器下载方式
  const blob = new Blob([jsonStr], { type: 'application/json' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = defaultFilename
  document.body.appendChild(a)
  a.click()
  document.body.removeChild(a)
  URL.revokeObjectURL(url)
  return { success: true, cancelled: false }
}

/**
 * Export phrases to CSV format
 * Tauri 环境下弹出保存对话框让用户选择路径，非 Tauri 环境回退到浏览器下载方式
 * @param {Array} categories - 分类数组
 * @param {Array} phrases - 短语数组
 * @param {string} defaultDir - 默认目录路径（可选，用于备份路径）
 * @returns {Promise<{success: boolean, cancelled?: boolean}>}
 */
export async function exportToCsv(categories, phrases, defaultDir) {
  const categoryMap = {}
  for (const c of categories) {
    categoryMap[c.id] = c.name
  }

  const headers = ['名称', '内容', '类型', '分类', '隐藏']
  const rows = phrases.map(p => {
    const categoryIds = p.category_ids || (p.category_id ? [p.category_id] : [])
    const categoryNames = categoryIds.map(id => categoryMap[id] || '').filter(Boolean).join(';')

    const content = Array.isArray(p.content)
      ? p.content.map(item => typeof item === 'object' ? (item.text ?? '') : (item ?? '')).join('\\n')
      : (p.content ?? '')

    return [
      `"${(p.name || '').replace(/"/g, '""')}"`,
      `"${content.replace(/"/g, '""')}"`,
      p.type || 'text',
      `"${categoryNames.replace(/"/g, '""')}"`,
      p.hidden ? '是' : '否'
    ].join(',')
  })

  const csvContent = '\uFEFF' + [headers.join(','), ...rows].join('\n')
  const defaultFilename = generateDefaultFilename('csv')

  if (isTauri) {
    const filePath = await chooseSavePath(defaultFilename, [
      { name: 'CSV', extensions: ['csv'] }
    ], defaultDir)
    if (!filePath) return { success: false, cancelled: true }

    // 确保文件扩展名是 .csv
    const finalPath = filePath.endsWith('.csv') ? filePath : filePath + '.csv'
    const success = await writeFile(finalPath, csvContent)
    return { success, cancelled: false }
  }

  // 非 Tauri 环境回退到浏览器下载方式
  const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8' })
  const url = URL.createObjectURL(blob)
  const a = document.createElement('a')
  a.href = url
  a.download = defaultFilename
  document.body.appendChild(a)
  a.click()
  document.body.removeChild(a)
  URL.revokeObjectURL(url)
  return { success: true, cancelled: false }
}

/**
 * Import phrases and categories from JSON file
 */
export async function importFromJson(fileContent, existingCategories, existingPhrases) {
  try {
    const data = JSON.parse(fileContent)
    
    if (!data.categories && !data.phrases) {
      return { success: false, message: '无效的导入文件格式' }
    }

    const categoryMap = {}
    const newCategories = []
    const existingCategoryIds = new Set(existingCategories.map(c => c.id))

    if (data.categories) {
      for (const cat of data.categories) {
        if (!existingCategoryIds.has(cat.id)) {
          newCategories.push({
            id: cat.id || generatePhraseId(),
            name: cat.name
          })
        }
        categoryMap[cat.id] = cat.id
      }
    }

    const newPhrases = []
    const existingPhraseIds = new Set(existingPhrases.map(p => p.id))

    if (data.phrases) {
      for (const phrase of data.phrases) {
        const newId = existingPhraseIds.has(phrase.id) ? generatePhraseId() : phrase.id
        
        const categoryIds = phrase.category_ids || (phrase.category_id ? [phrase.category_id] : [])
        
        newPhrases.push({
          id: newId,
          name: phrase.name,
          content: phrase.content,
          category_ids: categoryIds,
          type: phrase.type || 'text',
          hidden: phrase.hidden || false,
          default_output_index: phrase.default_output_index ?? null,
          after_execute_phrase_id: phrase.after_execute_phrase_id ?? null,
          after_execute_delay: phrase.after_execute_delay ?? null,
          shortcut: phrase.shortcut ?? null,
          is_basic_mode: phrase.is_basic_mode ?? null
        })
      }
    }

    return {
      success: true,
      categories: newCategories,
      phrases: newPhrases,
      stats: {
        categoriesCount: newCategories.length,
        phrasesCount: newPhrases.length
      }
    }
  } catch (error) {
    return { success: false, message: 'JSON 解析失败: ' + error.message }
  }
}

/**
 * Import phrases from CSV file
 */
export async function importFromCsv(fileContent, existingCategories, existingPhrases) {
  try {
    const lines = fileContent.replace(/^\uFEFF/, '').split('\n').filter(line => line.trim())
    
    if (lines.length < 2) {
      return { success: false, message: 'CSV 文件为空或格式不正确' }
    }

    const categoryMap = {}
    for (const c of existingCategories) {
      categoryMap[c.name] = c.id
    }

    const newPhrases = []

    for (let i = 1; i < lines.length; i++) {
      const fields = parseCsvLine(lines[i])
      if (fields.length < 3) continue

      const [name, content, type, categoriesStr, hidden] = fields

      const categoryIds = []
      if (categoriesStr) {
        const catNames = categoriesStr.split(';').filter(Boolean)
        for (const catName of catNames) {
          if (categoryMap[catName]) {
            categoryIds.push(categoryMap[catName])
          }
        }
      }

      newPhrases.push({
        id: generatePhraseId(),
        name: name.trim(),
        content: content.replace(/\\n/g, '\n'),
        category_ids: categoryIds,
        type: type || 'text',
        hidden: hidden === '是',
        default_output_index: null,
        after_execute_phrase_id: null,
        after_execute_delay: null,
        shortcut: null,
        is_basic_mode: null
      })
    }

    return {
      success: true,
      categories: [],
      phrases: newPhrases,
      stats: {
        categoriesCount: 0,
        phrasesCount: newPhrases.length
      }
    }
  } catch (error) {
    return { success: false, message: 'CSV 解析失败: ' + error.message }
  }
}

function parseCsvLine(line) {
  const fields = []
  let current = ''
  let inQuotes = false
  
  for (let i = 0; i < line.length; i++) {
    const char = line[i]
    
    if (inQuotes) {
      if (char === '"') {
        if (i + 1 < line.length && line[i + 1] === '"') {
          current += '"'
          i++
        } else {
          inQuotes = false
        }
      } else {
        current += char
      }
    } else {
      if (char === '"') {
        inQuotes = true
      } else if (char === ',') {
        fields.push(current)
        current = ''
      } else {
        current += char
      }
    }
  }
  
  fields.push(current)
  return fields
}

/**
 * 自动备份到指定目录
 * 备份文件名格式：quick_phrase_backup_YYYYMMDD_HHmmss.json
 * 备份不会被自动清理，可在备份管理页手动按时间清理
 * @param {string} backupDir - 备份目录路径
 * @param {Array} categories - 分类数组
 * @param {Array} phrases - 短语数组
 * @returns {Promise<{success: boolean, message?: string}>}
 */
export async function autoBackup(backupDir, categories, phrases) {
  if (!isTauri || !backupDir) return { success: false, message: '备份路径未设置' }

  try {
    // 生成备份数据
    const data = {
      version: '1.0',
      exportDate: new Date().toISOString(),
      backup: true,
      categories: categories.map(c => ({ id: c.id, name: c.name })),
      phrases: phrases.map(p => ({
        id: p.id,
        name: p.name,
        content: p.content,
        category_ids: p.category_ids || (p.category_id ? [p.category_id] : []),
        type: p.type || 'text',
        hidden: p.hidden || false,
        default_output_index: p.default_output_index ?? null,
        after_execute_phrase_id: p.after_execute_phrase_id ?? null,
        after_execute_delay: p.after_execute_delay ?? null,
        shortcut: p.shortcut ?? null,
        is_basic_mode: p.is_basic_mode ?? null
      }))
    }

    // 生成备份文件名
    const now = new Date()
    const pad = (n) => String(n).padStart(2, '0')
    const dateStr = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}`
    const timeStr = `${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`
    const backupFilename = `quick_phrase_backup_${dateStr}_${timeStr}.json`

    // 写入备份；旧备份仅由用户在备份管理页手动清理
    const success = await invoke('create_backup', {
      backupDir,
      fileName: backupFilename,
      content: JSON.stringify(data, null, 2)
    })

    return success ? { success: true } : { success: false, message: '备份失败' }
  } catch (error) {
    console.error('自动备份失败:', summarizeError(error))
    return { success: false, message: error.message || '备份失败' }
  }
}

/**
 * 获取默认备份目录（后端返回 <data_local_dir>/QuickPhrase/backups）
 * @returns {Promise<string>} 默认备份目录路径，失败时返回空字符串
 */
export async function getDefaultBackupDir() {
  if (!isTauri) return ''
  try {
    return await invoke('get_default_backup_dir')
  } catch (error) {
    console.error('获取默认备份目录失败:', summarizeError(error))
    return ''
  }
}

/**
 * 列出备份目录中的备份文件（按名称降序，最新在前）
 * @param {string} backupDir - 备份目录路径
 * @returns {Promise<Array<{name: string, path: string, size: number, modified: string|null}>>}
 */
export async function listBackupFiles(backupDir) {
  if (!isTauri || !backupDir) return []
  try {
    return await invoke('list_backups', { backupDir })
  } catch (error) {
    console.error('获取备份文件列表失败:', summarizeError(error))
    return []
  }
}

/**
 * 读取备份文件内容
 * @param {string} path - 备份文件完整路径
 * @returns {Promise<string|null>} 文件内容，失败时返回 null
 */
export async function readBackupFile(path) {
  if (!isTauri || !path) return null
  try {
    return await invoke('read_backup', { path })
  } catch (error) {
    console.error('读取备份文件失败:', summarizeError(error))
    return null
  }
}
