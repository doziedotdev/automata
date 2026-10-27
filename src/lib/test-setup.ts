// Lets `bun test` load Svelte rune modules (`*.svelte.ts`, such as the app state) by
// compiling them with Svelte's own compiler, the same way the Vite plugin does.

import { plugin } from 'bun';
import { compileModule } from 'svelte/compiler';

plugin({
	name: 'svelte-rune-modules',
	setup(build) {
		build.onLoad({ filter: /\.svelte\.(ts|js)$/ }, async ({ path }) => {
			const source = await Bun.file(path).text();
			const js = path.endsWith('.ts') ? new Bun.Transpiler({ loader: 'ts' }).transformSync(source) : source;
			return { contents: compileModule(js, { filename: path, generate: 'client' }).js.code, loader: 'js' };
		});
	}
});

// The app state reads `location` for browser-preview switches; give it an empty one.
if (typeof location === 'undefined') Object.assign(globalThis, { location: new URL('http://localhost/') });
