/** Shortest exact spelling of a duration: `50ms`, `1.5s`, `15s`, `2m`. Round-trips through the script parser. */
export function formatMs(ms: number): string {
	if (ms >= 60_000 && ms % 60_000 === 0) return `${ms / 60_000}m`;
	if (ms >= 1000) return `${+(ms / 1000).toFixed(3)}s`;
	return `${ms}ms`;
}

/** Friendlier duration for prose: `15 s`, `1.5 s`, `250 ms`, `2 min`. */
export function formatDuration(ms: number): string {
	if (ms >= 60_000 && ms % 60_000 === 0) return `${ms / 60_000} min`;
	if (ms >= 1000) return `${+(ms / 1000).toFixed(2)} s`;
	return `${ms} ms`;
}

/** Stopwatch time: `0:07`, `3:42`, `1:02:09`. */
export function formatClock(ms: number): string {
	const total = Math.floor(ms / 1000);
	const h = Math.floor(total / 3600);
	const m = Math.floor((total % 3600) / 60);
	const s = total % 60;
	const ss = String(s).padStart(2, '0');
	return h > 0 ? `${h}:${String(m).padStart(2, '0')}:${ss}` : `${m}:${ss}`;
}

/**
 * Make whitespace you couldn't otherwise see visible: ␣ for spaces that are leading,
 * trailing, doubled or the whole text; ⏎ for newlines; ⇥ for tabs. Single spaces
 * between words stay spaces so sentences stay readable.
 */
export function visibleWhitespace(text: string): string {
	const marked = text.replace(/\n/g, '⏎').replace(/\t/g, '⇥');
	if (!marked.trim()) return marked.replace(/ /g, '␣');
	return marked
		.replace(/^ +| +$/g, (m) => '␣'.repeat(m.length))
		.replace(/ {2,}/g, (m) => '␣'.repeat(m.length));
}

export function formatCount(n: number): string {
	return n.toLocaleString('en-US');
}

export function plural(n: number, one: string, many = `${one}s`): string {
	return `${formatCount(n)} ${n === 1 ? one : many}`;
}
