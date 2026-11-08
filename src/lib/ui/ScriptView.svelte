<script lang="ts">
	import { CircleAlert, CircleCheck } from '@lucide/svelte';
	import { app } from '$lib/app.svelte';
	import { parseScript, printScript, type ScriptError } from '$lib/script';
	import type { Step } from '$lib/types';
	import { chainError } from '$lib/chain';

	const m = $derived(app.current!);

	let text = $state('');
	let error = $state<ScriptError | null>(null);
	let focused = $state(false);
	let area = $state<HTMLTextAreaElement | null>(null);
	let pre = $state<HTMLPreElement | null>(null);
	let gutter = $state<HTMLDivElement | null>(null);
	let timer: ReturnType<typeof setTimeout> | undefined;
	/** The canonical text of the steps we last showed or applied. */
	let shown = '';

	// Follow outside changes (undo, the chain view, switching macros) while not typing.
	$effect(() => {
		const printed = printScript($state.snapshot(m.steps) as Step[], app.macros);
		if (!focused && printed !== shown) {
			text = printed;
			shown = printed;
			error = null;
		}
	});

	function apply() {
		const current = $state.snapshot(m.steps) as Step[];
		const r = parseScript(text, current, app.macros);
		if (!r.ok) {
			error = r.error;
			return;
		}
		const invalid = chainError(app.macros.map((x) => x.id === m.id ? { ...x, steps: r.steps } : x));
		if (invalid) { error = { line: 1, col: 1, message: invalid }; return; }
		error = null;
		const next = printScript(r.steps, app.macros);
		if (next !== printScript(current, app.macros)) {
			app.editSteps((s) => s.splice(0, s.length, ...r.steps), 'script');
		}
		shown = next;
	}

	function input() {
		clearTimeout(timer);
		timer = setTimeout(apply, 250);
	}

	function blur() {
		focused = false;
		clearTimeout(timer);
		apply();
		// Tidy into the canonical form once the user leaves, if it parsed.
		if (!error) text = shown;
	}

	function keydown(e: KeyboardEvent) {
		const ctrl = e.ctrlKey || e.metaKey;
		if (ctrl && (e.key === 'Enter' || e.key.toLowerCase() === 'e' || e.key.toLowerCase() === 'z' || e.key.toLowerCase() === 'y')) {
			// Let run, view switch and undo reach the app; apply first so undo sees this text.
			apply();
			return;
		}
		e.stopPropagation();
		if (e.key === 'Tab' && !e.shiftKey) {
			e.preventDefault();
			insertAtCursor('  ');
		}
	}

	function insertAtCursor(snippet: string) {
		if (!area) return;
		const { selectionStart: a, selectionEnd: b } = area;
		text = text.slice(0, a) + snippet + text.slice(b);
		const at = a + snippet.length;
		requestAnimationFrame(() => {
			area?.focus();
			area?.setSelectionRange(at, at);
		});
		input();
	}

	function insertLine(snippet: string) {
		if (!area) return;
		// Insert on a new line after the caret's line, keeping its indentation.
		const at = area.selectionEnd;
		const lineEnd = text.indexOf('\n', at);
		const end = lineEnd < 0 ? text.length : lineEnd;
		const lineStart = text.lastIndexOf('\n', at - 1) + 1;
		const indent = /^[ \t]*/.exec(text.slice(lineStart))?.[0] ?? '';
		const prefix = text.trim() ? `\n${indent}` : '';
		snippet = snippet.replace(/\n/g, `\n${indent}`);
		text = text.slice(0, end) + prefix + snippet + text.slice(end);
		const caret = end + prefix.length + snippet.length;
		requestAnimationFrame(() => {
			area?.focus();
			area?.setSelectionRange(caret, caret);
		});
		input();
	}

	function sync() {
		if (!area) return;
		if (pre) {
			pre.scrollTop = area.scrollTop;
			pre.scrollLeft = area.scrollLeft;
		}
		if (gutter) gutter.scrollTop = area.scrollTop;
	}

	const TOKEN =
		/(\/\/[^\n]*)|("(?:[^"\\\n]|\\.)*"?|'(?:[^'\\\n]|\\.)*'?)|(#[a-z0-9_-]+)|(±|\+-)?(\b\d+(?:\.\d+)?\s*(?:ms|msecs?|milliseconds?|s|secs?|seconds?|m|mins?|minutes?|h|hrs?|hours?|px|x|×|times?)?\b|[x×]\d+\b)|(\b(?:skip|double|click|doubleclick|mousedown|mouseup|press|release|move|drag|path|scroll|key|keydown|keyup|hold|type|wait|sleep|delay|repeat|loop|forever|run|macro)\b)|([{}])/gi;

	function escape(s: string) {
		return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
	}

	const highlighted = $derived.by(() => {
		let out = '';
		let last = 0;
		for (const match of text.matchAll(TOKEN)) {
			const i = match.index ?? 0;
			out += escape(text.slice(last, i));
			const [all, comment, str, ref, , num, cmd, brace] = match;
			const cls = comment ? 'c' : str ? 's' : ref ? 'r' : num ? 'n' : cmd ? 'k' : brace ? 'b' : '';
			out += cls ? `<span class="${cls}">${escape(all)}</span>` : escape(all);
			last = i + all.length;
		}
		return out + escape(text.slice(last)) + '\n';
	});

	const lines = $derived(text.split('\n').length);

	const REFERENCE: { title: string; items: [string, string][] }[] = [
		{
			title: 'Mouse',
			items: [
				['click 15x every 50ms', 'repeated clicks'],
				['right click at 1204, 640', 'a position on screen'],
				['double click', 'two quick clicks'],
				['drag from 100, 200 to 400, 200 over 500ms', 'press, move, release'],
				['move to 800, 600 over 300ms human', 'curved like a hand'],
				['move by 40, 0', 'raw motion, for games'],
				['scroll down 3', 'wheel notches']
			]
		},
		{
			title: 'Keyboard',
			items: [
				['press ctrl+s', 'a key or combo'],
				['press space 3x every 100ms', 'repeated presses'],
				['hold w for 2s', 'hold a key down'],
				['type "hello" every 30ms', 'text, key by key'],
				['keydown shift … keyup shift', 'hold across steps']
			]
		},
		{
			title: 'Time and loops',
			items: [
				['wait 15s', 'or 500ms, 2m'],
				['wait 2s ±300ms', 'a little random'],
				['wait 1-3s', 'random in a range'],
				['repeat 3x {\n  …\n}', 'loop a block'],
				['repeat forever {\n  …\n}', 'until you stop it'],
				['run "Macro name"', 'saved macro, with its own runs and speed'],
				['skip click', 'keep, but don’t run']
			]
		}
	];
</script>

<div class="script">
	<div class="editor" class:invalid={!!error}>
		<div class="gutter" bind:this={gutter} aria-hidden="true">
			{#each { length: lines } as _, i (i)}
				<span class:bad={error?.line === i + 1}>{i + 1}</span>
			{/each}
		</div>
		<div class="code">
			<pre bind:this={pre} aria-hidden="true">{@html highlighted}</pre>
			<textarea
				bind:this={area}
				bind:value={text}
				spellcheck="false"
				autocomplete="off"
				aria-label="Macro script"
				aria-invalid={!!error}
				aria-describedby="script-status"
				oninput={input}
				onscroll={sync}
				onfocus={() => (focused = true)}
				onblur={blur}
				onkeydown={keydown}
			></textarea>
		</div>
	</div>

	<p class="statusline" id="script-status" class:bad={!!error} aria-live="polite">
		{#if error}
			<CircleAlert size={15} /> <span>Line {error.line}, column {error.col}: {error.message}</span>
		{:else}
			<CircleCheck size={15} /> <span>Valid. Changes apply as you type; the chain view shows the same steps.</span>
		{/if}
	</p>

	<aside class="reference" aria-label="Script reference">
		{#each REFERENCE as group (group.title)}
			<h3>{group.title}</h3>
			<ul>
				{#each group.items as [code, what] (code)}
					<li>
						<button onmousedown={(e) => e.preventDefault()} onclick={() => insertLine(code.replace('…', 'click'))} title="Insert at the cursor">
							<code>{code.split('\n')[0]}{code.includes('\n') ? ' … }' : ''}</code>
							<span>{what}</span>
						</button>
					</li>
				{/each}
			</ul>
		{/each}
		<p class="tip">Copy steps in the chain view (Ctrl+C) to get them as text, and paste text there (Ctrl+V) to turn it into steps.</p>
	</aside>
</div>

<style>
	.script {
		height: 100%;
		display: grid;
		grid-template-columns: minmax(0, 1fr) 300px;
		grid-template-rows: minmax(0, 1fr) auto;
		gap: 10px 18px;
		padding: 4px 28px 18px 34px;
	}
	.editor {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		border-radius: var(--r);
		border: 1px solid var(--line);
		background: var(--ground-2);
		overflow: hidden;
		transition: border-color var(--fast) var(--ease);
	}
	.editor:focus-within {
		border-color: var(--indigo);
	}
	.editor.invalid {
		border-color: var(--madder);
	}
	.gutter {
		display: grid;
		align-content: start;
		padding: 14px 10px 14px 14px;
		overflow: hidden;
		color: var(--ink-3);
		font: 13px/22px var(--font-code);
		text-align: right;
		border-right: 1px solid var(--line);
		user-select: none;
	}
	.gutter .bad {
		color: var(--madder);
		font-weight: 700;
	}
	.code {
		position: relative;
		min-width: 0;
	}
	pre,
	textarea {
		position: absolute;
		inset: 0;
		margin: 0;
		padding: 14px 16px;
		font: 13px/22px var(--font-code);
		white-space: pre;
		tab-size: 2;
		overflow: auto;
		border: 0;
	}
	pre {
		color: var(--ink);
		pointer-events: none;
		scrollbar-width: none;
	}
	pre::-webkit-scrollbar {
		display: none;
	}
	textarea {
		color: transparent;
		background: transparent;
		caret-color: var(--ink);
		resize: none;
		outline: none;
	}
	textarea::selection {
		background: var(--indigo-tint);
		color: transparent;
	}
	pre :global(.k) {
		color: var(--indigo);
		font-weight: 700;
	}
	pre :global(.n) {
		color: var(--thread-keys);
	}
	pre :global(.s) {
		color: var(--woad);
	}
	pre :global(.r) {
		color: var(--thread-motion);
	}
	pre :global(.c) {
		color: var(--ink-3);
		font-style: italic;
	}
	pre :global(.b) {
		color: var(--ink-2);
		font-weight: 700;
	}
	.statusline {
		grid-column: 1;
		display: flex;
		align-items: center;
		gap: 8px;
		color: var(--ink-2);
		font-size: 13px;
	}
	.statusline :global(svg) {
		color: var(--woad);
		flex-shrink: 0;
	}
	.statusline.bad {
		color: var(--madder);
		font-weight: 600;
	}
	.statusline.bad :global(svg) {
		color: var(--madder);
	}
	.reference {
		grid-column: 2;
		grid-row: 1 / 3;
		overflow-y: auto;
		padding-right: 4px;
	}
	.reference h3 {
		font-size: 12px;
		font-weight: 600;
		color: var(--ink-3);
		margin: 4px 0 6px;
	}
	.reference ul {
		list-style: none;
		margin: 0 0 14px;
		padding: 0;
		display: grid;
		gap: 2px;
	}
	.reference button {
		display: grid;
		gap: 1px;
		width: 100%;
		padding: 6px 8px;
		border-radius: var(--r-sm);
		text-align: left;
		transition: background var(--fast) var(--ease);
	}
	.reference button:hover {
		background: var(--card);
	}
	.reference code {
		font: 12.5px/1.4 var(--font-code);
		color: var(--ink);
	}
	.reference span {
		font-size: 12px;
		color: var(--ink-3);
	}
	.tip {
		font-size: 12px;
		color: var(--ink-3);
		padding: 8px;
		border-top: 1px solid var(--line);
	}
	@media (max-width: 1080px) {
		.script {
			grid-template-columns: minmax(0, 1fr);
		}
		.reference {
			display: none;
		}
	}
</style>
