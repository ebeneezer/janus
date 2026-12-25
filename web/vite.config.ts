// SPDX-License-Identifier: GPL-3.0-or-later
import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { viteSingleFile } from 'vite-plugin-singlefile'

export default defineConfig({
	plugins: [svelte(), viteSingleFile()],
	build: { target: 'es2022', rolldownOptions: { experimental: { lazyBarrel: true } } }
})
