export function xmlToJsonValue(xml) {
  const doc = new DOMParser().parseFromString(xml, 'text/xml')
  if (doc.querySelector('parsererror')) throw new Error('Invalid XML')
  const convert = element => {
    const result = {}
    for (const attr of Array.from(element.attributes || [])) result[`@${attr.name}`] = attr.value
    const elementChildren = Array.from(element.children || [])
    for (const child of elementChildren) {
      const value = convert(child)
      if (child.nodeName in result) result[child.nodeName] = Array.isArray(result[child.nodeName]) ? [...result[child.nodeName], value] : [result[child.nodeName], value]
      else result[child.nodeName] = value
    }
    const text = Array.from(element.childNodes).filter(node => node.nodeType === Node.TEXT_NODE || node.nodeType === Node.CDATA_SECTION_NODE).map(node => node.textContent).join('').trim()
    if (text) result['#text'] = text
    return Object.keys(result).length ? result : ''
  }
  return { [doc.documentElement.nodeName]: convert(doc.documentElement) }
}

const safeName = name => /^[A-Za-z_][\w.-]*$/.test(name) ? name : 'item'
export function jsonValueToXml(value, rootName = 'root') {
  const render = (name, item) => {
    const tag = safeName(name)
    if (Array.isArray(item)) return item.map(child => render(tag, child)).join('')
    if (item === null || item === undefined) return `<${tag}/>`
    if (typeof item !== 'object') return `<${tag}>${String(item).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')}</${tag}>`
    const attrs = Object.entries(item).filter(([key]) => key.startsWith('@')).map(([key, val]) => ` ${safeName(key.slice(1))}="${String(val).replace(/&/g, '&amp;').replace(/"/g, '&quot;')}"`).join('')
    const text = item['#text'] == null ? '' : String(item['#text']).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    const children = Object.entries(item).filter(([key]) => !key.startsWith('@') && key !== '#text').map(([key, val]) => render(key, val)).join('')
    return `<${tag}${attrs}>${text}${children}</${tag}>`
  }
  return render(rootName, value)
}
