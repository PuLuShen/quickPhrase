/**
 * XML 格式化工具
 * 提供强大的 XML 格式化、压缩和错误处理功能
 */

/**
 * XML 格式化选项
 * @typedef {Object} XmlFormatOptions
 * @property {number} indentSize - 缩进大小
 * @property {string} indentChar - 缩进字符（空格或制表符）
 * @property {boolean} sortAttributes - 是否排序属性
 * @property {boolean} useSelfClosingTags - 是否使用自闭合标签
 * @property {boolean} preserveWhitespace - 是否保留空白文本节点
 * @property {boolean} removeComments - 是否移除注释
 */

/**
 * XML 解析错误信息
 * @typedef {Object} XmlParseError
 * @property {string} message - 错误消息
 * @property {number} line - 错误行号
 * @property {number} column - 错误列号
 * @property {string} context - 错误上下文
 */

/**
 * 默认格式化选项
 */
export const DEFAULT_FORMAT_OPTIONS = {
  indentSize: 2,
  indentChar: ' ', // 空格
  sortAttributes: false,
  useSelfClosingTags: true,
  preserveWhitespace: false,
  removeComments: false
}

/**
 * 缩进预设选项
 */
export const INDENT_PRESETS = [
  { id: 'spaces-2', value: { indentSize: 2, indentChar: ' ' } },
  { id: 'spaces-4', value: { indentSize: 4, indentChar: ' ' } },
  { id: 'tab', value: { indentSize: 1, indentChar: '\t' } }
]

/**
 * 解析 XML 错误信息
 * @param {string} xmlString - XML 字符串
 * @param {Document} xmlDoc - 解析后的 XML 文档
 * @returns {XmlParseError|null} 解析错误信息
 */
export function parseXmlError(xmlString, xmlDoc) {
  const parseError = xmlDoc.querySelector('parsererror')
  if (!parseError) return null

  const errorText = parseError.textContent || ''
  
  // 尝试提取错误位置信息
  let line = 0
  let column = 0
  let message = errorText.split('\n')[0] || 'XML 格式错误'
  
  // 尝试从错误消息中提取行号和列号
  const lineMatch = errorText.match(/line\s+(\d+)/i)
  const columnMatch = errorText.match(/column\s+(\d+)/i)
  
  if (lineMatch) line = parseInt(lineMatch[1], 10)
  if (columnMatch) column = parseInt(columnMatch[1], 10)
  
  // 获取错误上下文（错误位置附近的代码）
  let context = ''
  if (line > 0) {
    const lines = xmlString.split('\n')
    const startLine = Math.max(0, line - 3)
    const endLine = Math.min(lines.length, line + 2)
    
    context = lines.slice(startLine, endLine)
      .map((l, i) => {
        const lineNum = startLine + i + 1
        const prefix = lineNum === line ? '>>> ' : '    '
        return `${prefix}${lineNum}: ${l}`
      })
      .join('\n')
  }
  
  return {
    message,
    line,
    column,
    context
  }
}

/**
 * 对 XML 属性进行排序
 * @param {Element} element - XML 元素
 * @returns {Array} 排序后的属性数组
 */
/**
 * 格式化属性字符串
 * @param {NamedNodeMap} attributes - 属性集合
 * @param {boolean} sort - 是否排序
 * @returns {string} 格式化后的属性字符串
 */
function formatAttributes(attributes, sort = false) {
  if (!attributes || attributes.length === 0) return ''
  
  let attrs = Array.from(attributes)
  
  if (sort) {
    attrs = attrs.sort((a, b) => a.name.localeCompare(b.name))
  }
  
  return attrs.map(attr => `${attr.name}="${escapeXml(attr.value)}"`).join(' ')
}

/**
 * XML 转义
 * @param {string} str - 需要转义的字符串
 * @returns {string} 转义后的字符串
 */
function escapeXml(str) {
  return str
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&apos;')
}

/**
 * 格式化 XML 节点
 * @param {Node} node - XML 节点
 * @param {XmlFormatOptions} options - 格式化选项
 * @param {string} indent - 当前缩进
 * @param {Array<string>} output - 输出数组
 */
function formatNode(node, options, indent, output) {
  const indentStr = options.indentChar.repeat(options.indentSize)
  
  switch (node.nodeType) {
    case Node.ELEMENT_NODE: {
      const element = node
      const tagName = element.tagName
      const attributes = formatAttributes(element.attributes, options.sortAttributes)
      const attrStr = attributes ? ` ${attributes}` : ''
      
      const children = Array.from(element.childNodes)
      const hasElementChildren = children.some(child => child.nodeType === Node.ELEMENT_NODE)
      const hasTextChildren = children.some(child => 
        child.nodeType === Node.TEXT_NODE && child.textContent.trim()
      )
      const hasCdataChildren = children.some(child => child.nodeType === Node.CDATA_SECTION_NODE)
      const hasMixedContent = hasElementChildren && (hasTextChildren || hasCdataChildren)

      // 混合内容中的空白具有语义，不能为了“美化”而拆行或 trim。
      if (hasMixedContent) {
        const serializer = new XMLSerializer()
        output.push(`${indent}${serializer.serializeToString(element)}`)
        return
      }
      
      // 处理自闭合标签
      if (children.length === 0) {
        if (options.useSelfClosingTags) {
          output.push(`${indent}<${tagName}${attrStr}/>`)
        } else {
          output.push(`${indent}<${tagName}${attrStr}></${tagName}>`)
        }
        return
      }
      
      // 处理只有文本内容的元素
      if (!hasElementChildren && (hasTextChildren || hasCdataChildren)) {
        const serializer = new XMLSerializer()
        const inner = children.map(child => serializer.serializeToString(child)).join('')
        if (inner) {
          output.push(`${indent}<${tagName}${attrStr}>${inner}</${tagName}>`)
        } else {
          if (options.useSelfClosingTags) {
            output.push(`${indent}<${tagName}${attrStr}/>`)
          } else {
            output.push(`${indent}<${tagName}${attrStr}></${tagName}>`)
          }
        }
        return
      }
      
      // 处理有子元素的元素
      output.push(`${indent}<${tagName}${attrStr}>`)
      
      children.forEach(child => {
        if (child.nodeType === Node.ELEMENT_NODE || 
            (child.nodeType === Node.TEXT_NODE && child.textContent.trim()) ||
            (child.nodeType === Node.COMMENT_NODE && !options.removeComments)) {
          formatNode(child, options, indent + indentStr, output)
        }
      })
      
      output.push(`${indent}</${tagName}>`)
      break
    }
    
    case Node.TEXT_NODE: {
      const rawText = node.textContent || ''
      const text = options.preserveWhitespace ? rawText : rawText.trim()
      if (text) {
        output.push(`${indent}${escapeXml(text)}`)
      }
      break
    }

    case Node.CDATA_SECTION_NODE:
      output.push(`${indent}<![CDATA[${node.data}]]>`)
      break
    
    case Node.COMMENT_NODE: {
      if (!options.removeComments) {
        output.push(`${indent}<!--${node.textContent}-->`)
      }
      break
    }
    
    case Node.PROCESSING_INSTRUCTION_NODE: {
      output.push(`${indent}<?${node.target} ${node.data}?>`)
      break
    }
    
    case Node.DOCUMENT_TYPE_NODE: {
      output.push(`${indent}<!DOCTYPE ${node.name}>`)
      break
    }
  }
}

/**
 * 格式化 XML
 * @param {string} xmlString - XML 字符串
 * @param {XmlFormatOptions} options - 格式化选项
 * @returns {Object} 格式化结果 { success: boolean, data?: string, error?: XmlParseError }
 */
export function formatXml(xmlString, options = {}) {
  const opts = { ...DEFAULT_FORMAT_OPTIONS, ...options }
  
  if (!xmlString || !xmlString.trim()) {
    return {
      success: false,
      error: {
        message: 'XML 内容为空',
        line: 0,
        column: 0,
        context: ''
      }
    }
  }
  
  try {
    const parser = new DOMParser()
    const xmlDoc = parser.parseFromString(xmlString, 'text/xml')
    
    // 检查解析错误
    const error = parseXmlError(xmlString, xmlDoc)
    if (error) {
      return {
        success: false,
        error
      }
    }
    
    // 格式化完整文档，保留声明、DOCTYPE、注释、PI 与 CDATA。
    const output = []
    const declaration = xmlString.match(/^\s*(<\?xml[\s\S]*?\?>)/i)?.[1]
    if (declaration) output.push(declaration)
    for (const node of Array.from(xmlDoc.childNodes)) {
      if (node.nodeType === Node.PROCESSING_INSTRUCTION_NODE && node.target?.toLowerCase() === 'xml') continue
      formatNode(node, opts, '', output)
    }
    
    return {
      success: true,
      data: output.join('\n')
    }
  } catch (error) {
    return {
      success: false,
      error: {
        message: error.message || 'XML 解析失败',
        line: 0,
        column: 0,
        context: ''
      }
    }
  }
}

/**
 * 压缩 XML（移除所有不必要的空白）
 * @param {string} xmlString - XML 字符串
 * @returns {Object} 压缩结果 { success: boolean, data?: string, error?: XmlParseError }
 */
export function compressXml(xmlString) {
  if (!xmlString || !xmlString.trim()) {
    return {
      success: false,
      error: {
        message: 'XML 内容为空',
        line: 0,
        column: 0,
        context: ''
      }
    }
  }
  
  try {
    const parser = new DOMParser()
    const xmlDoc = parser.parseFromString(xmlString, 'text/xml')
    
    // 检查解析错误
    const error = parseXmlError(xmlString, xmlDoc)
    if (error) {
      return {
        success: false,
        error
      }
    }
    
    // 只移除元素之间的纯空白节点，绝不压缩文本、CDATA 或属性值。
    const removeFormattingWhitespace = (node) => {
      for (const child of Array.from(node.childNodes || [])) {
        if (child.nodeType === Node.TEXT_NODE && !child.nodeValue.trim()) {
          node.removeChild(child)
        } else {
          removeFormattingWhitespace(child)
        }
      }
    }
    removeFormattingWhitespace(xmlDoc)
    const serializer = new XMLSerializer()
    const compressed = serializer.serializeToString(xmlDoc).trim()
    
    return {
      success: true,
      data: compressed
    }
  } catch (error) {
    return {
      success: false,
      error: {
        message: error.message || 'XML 压缩失败',
        line: 0,
        column: 0,
        context: ''
      }
    }
  }
}

/**
 * 验证 XML 格式
 * @param {string} xmlString - XML 字符串
 * @returns {Object} 验证结果 { valid: boolean, error?: XmlParseError }
 */
export function validateXml(xmlString) {
  if (!xmlString || !xmlString.trim()) {
    return {
      valid: false,
      error: {
        message: 'XML 内容为空',
        line: 0,
        column: 0,
        context: ''
      }
    }
  }
  
  try {
    const parser = new DOMParser()
    const xmlDoc = parser.parseFromString(xmlString, 'text/xml')
    
    const error = parseXmlError(xmlString, xmlDoc)
    if (error) {
      return {
        valid: false,
        error
      }
    }
    
    return {
      valid: true
    }
  } catch (error) {
    return {
      valid: false,
      error: {
        message: error.message || 'XML 验证失败',
        line: 0,
        column: 0,
        context: ''
      }
    }
  }
}

/**
 * 格式化错误消息为用户友好的文本
 * @param {XmlParseError} error - 错误对象
 * @returns {string} 格式化后的错误消息
 */
export function formatErrorMessage(error) {
  if (!error) return '未知错误'
  
  let message = error.message
  
  if (error.line > 0) {
    message += `\n位置：第 ${error.line} 行`
    if (error.column > 0) {
      message += `，第 ${error.column} 列`
    }
  }
  
  if (error.context) {
    message += `\n\n错误上下文：\n${error.context}`
  }
  
  return message
}
