import { BlockNoteEditor } from '@blocknote/core'
import { describe, expect, it } from 'vitest'
import { schema } from './editorSchemaModel'
import { getInkSlashMenuItems } from './inkEditorFormattingConfig'

describe('Markdown editor feature boundary', () => {
  it('offers Markdown diagram tools without a whiteboard insertion command', () => {
    const editor = BlockNoteEditor.create({ schema })
    const keys = getInkSlashMenuItems(editor, '').map(item => item.key)
    expect(keys).toContain('mermaid')
    expect(keys).toContain('math')
    expect(keys).not.toContain('whiteboard')
  })

  it('registers supported document blocks without a legacy canvas block', () => {
    const types = Object.keys(schema.blockSchema)
    expect(types).toContain('codeBlock')
    expect(types).toContain('mermaidBlock')
    expect(types).not.toContain('tldrawBlock')
  })
})
