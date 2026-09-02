/**
 * 深拷贝工具函数
 * 支持对象、数组、基本类型的深拷贝
 * 适用于短语数据等纯数据结构的拷贝（不包含函数、Symbol、循环引用等）
 */

export function deepClone(obj) {
  if (obj === null || typeof obj !== 'object') {
    return obj
  }

  if (Array.isArray(obj)) {
    return obj.map(item => deepClone(item))
  }

  if (obj instanceof Date) {
    return new Date(obj.getTime())
  }

  const cloned = {}
  for (const key in obj) {
    if (Object.prototype.hasOwnProperty.call(obj, key)) {
      cloned[key] = deepClone(obj[key])
    }
  }
  return cloned
}
