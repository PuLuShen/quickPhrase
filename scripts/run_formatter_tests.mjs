import { chromium } from 'playwright'
import assert from 'node:assert/strict'

const browser = await chromium.launch({
  executablePath: 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
  headless: true,
})
try {
  const page = await browser.newPage()
  await page.goto('http://127.0.0.1:5173/')
  const result = await page.evaluate(async () => {
    const xml = await import('/src/utils/xmlFormatter.js')
    const json = await import('/src/utils/jsonFormatter.js')
    const source = '<?xml version="1.0"?><!DOCTYPE root><root><p>Hello <b>world</b> !</p><code><![CDATA[a < b]]></code><text>a    b</text></root>'
    const parsed = json.parseJsonDetailed('{"name":"中文😀","id":9223372036854775807}')
    return {
      formattedXml: xml.formatXml(source).data,
      compressedXml: xml.compressXml(source).data,
      unsafe: parsed.unsafeIntegers,
      jsonOutput: json.restoreProtectedIntegers(json.stringifyJson(parsed.data, { indent: 2, unicodeEscaped: true }), parsed.protectedValues),
    }
  })
  assert.match(result.formattedXml, /<!DOCTYPE root>/)
  assert.match(result.formattedXml, /<!\[CDATA\[a < b\]\]>/)
  assert.match(result.formattedXml, /<p>Hello <b>world<\/b> !<\/p>/)
  assert.match(result.compressedXml, /<text>a    b<\/text>/)
  assert.deepEqual(result.unsafe, ['9223372036854775807'])
  assert.match(result.jsonOutput, /9223372036854775807/)
  assert.match(result.jsonOutput, /\\u4e2d\\u6587/)
  assert.match(result.jsonOutput, /\\ud83d\\ude00/)
  console.log('formatter browser tests passed')
} finally {
  await browser.close()
}
