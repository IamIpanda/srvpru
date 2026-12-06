import { readdir, readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { build } from 'vite'
import { define_plugin_config } from '@srvpro/portal-sdk/vite'

const PATTERN = /^\/\/\s*SRVPRO_PLUGIN_NAME\s+(\S+)/
const OUT_DIR = join(import.meta.dirname, 'dist')

async function build_plugins(directory) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const file = join(directory, entry.name)
    if (entry.isDirectory()) {
      await build_plugins(file)
      continue
    }
    if (!entry.name.endsWith('.tsx')) continue
    const match = PATTERN.exec(await readFile(file, 'utf8'))
    if (match === null) continue
    await build(define_plugin_config({ entry: file, fileName: match[1], outDir: OUT_DIR }))
  }
}

await build_plugins(join(import.meta.dirname, 'src/adapter'))

