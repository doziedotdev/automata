// Key names, mirrored from src-tauri/src/keys.rs so the editor can validate and
// canonicalise combos instantly. The Rust side remains the authority at run time.

const CANONICAL = [
	'Ctrl', 'Shift', 'Alt', 'Win', 'RCtrl', 'RShift', 'RAlt', 'RWin',
	'Enter', 'NumEnter', 'Esc', 'Tab', 'Space', 'Backspace', 'Delete', 'Insert',
	'Home', 'End', 'PageUp', 'PageDown', 'Up', 'Down', 'Left', 'Right',
	'CapsLock', 'NumLock', 'ScrollLock', 'PrintScreen', 'Pause', 'Menu',
	'Num0', 'Num1', 'Num2', 'Num3', 'Num4', 'Num5', 'Num6', 'Num7', 'Num8', 'Num9',
	'NumMultiply', 'NumAdd', 'NumSubtract', 'NumDecimal', 'NumDivide',
	'VolumeMute', 'VolumeDown', 'VolumeUp', 'MediaNext', 'MediaPrev', 'MediaStop', 'MediaPlay',
	';', '=', ',', '-', '.', '/', '`', '[', '\\', ']', "'"
];

const ALIASES: Record<string, string> = {
	control: 'Ctrl', lctrl: 'Ctrl', lshift: 'Shift', lalt: 'Alt', option: 'Alt',
	lwin: 'Win', windows: 'Win', super: 'Win', cmd: 'Win', meta: 'Win',
	return: 'Enter', escape: 'Esc', del: 'Delete', ins: 'Insert', pgup: 'PageUp', pgdn: 'PageDown',
	arrowup: 'Up', arrowdown: 'Down', arrowleft: 'Left', arrowright: 'Right',
	caps: 'CapsLock', prtsc: 'PrintScreen', apps: 'Menu',
	semicolon: ';', equals: '=', comma: ',', minus: '-', period: '.', slash: '/',
	backquote: '`', bracketleft: '[', backslash: '\\', bracketright: ']', quote: "'"
};

const BY_LOWER = new Map<string, string>(CANONICAL.map((n) => [n.toLowerCase(), n]));

const MODIFIER_RANK: Record<string, number> = {
	Ctrl: 0, RCtrl: 0, Alt: 1, RAlt: 1, Shift: 2, RShift: 2, Win: 3, RWin: 3
};

export function isModifier(name: string): boolean {
	return name in MODIFIER_RANK;
}

export function parseKey(raw: string): string | null {
	const name = raw.trim();
	if (!name) return null;
	const lower = name.toLowerCase();
	const known = BY_LOWER.get(lower) ?? ALIASES[lower];
	if (known) return known;
	if (/^[a-z0-9]$/i.test(name)) return name.toUpperCase();
	const f = /^f(\d{1,2})$/i.exec(name);
	if (f && +f[1] >= 1 && +f[1] <= 24) return `F${+f[1]}`;
	const vk = /^vk_([0-9a-f]{1,2})$/i.exec(name);
	if (vk && parseInt(vk[1], 16) > 0) return `VK_${vk[1].toUpperCase().padStart(2, '0')}`;
	return null;
}

export type ComboResult = { ok: true; combo: string; keys: string[] } | { ok: false; error: string };

/** `s+shift+control` → `Ctrl+Shift+S`. Mirrors `keys::canonical_combo`. */
export function parseCombo(raw: string): ComboResult {
	const combo = raw.trim();
	if (!combo) return { ok: false, error: 'No key given' };
	const keys: string[] = [];
	for (const part of combo.split('+')) {
		const key = parseKey(part);
		if (!key) {
			return {
				ok: false,
				error: part.trim()
					? `Unknown key "${part.trim()}"`
					: `"${combo}" has an empty key; write the + key as NumAdd or Shift+=`
			};
		}
		if (!keys.includes(key)) keys.push(key);
	}
	keys.sort((a, b) => (MODIFIER_RANK[a] ?? 4) - (MODIFIER_RANK[b] ?? 4));
	return { ok: true, combo: keys.join('+'), keys };
}

/** Split a canonical combo into its keys for keycap display. */
export function comboKeys(combo: string): string[] {
	const r = parseCombo(combo);
	return r.ok ? r.keys : combo.split('+');
}

const CODE_NAMES: Record<string, string> = {
	ControlLeft: 'Ctrl', ControlRight: 'RCtrl', ShiftLeft: 'Shift', ShiftRight: 'RShift',
	AltLeft: 'Alt', AltRight: 'RAlt', MetaLeft: 'Win', MetaRight: 'RWin',
	Enter: 'Enter', NumpadEnter: 'NumEnter', Escape: 'Esc', Tab: 'Tab', Space: 'Space',
	Backspace: 'Backspace', Delete: 'Delete', Insert: 'Insert', Home: 'Home', End: 'End',
	PageUp: 'PageUp', PageDown: 'PageDown', ArrowUp: 'Up', ArrowDown: 'Down',
	ArrowLeft: 'Left', ArrowRight: 'Right', CapsLock: 'CapsLock', NumLock: 'NumLock',
	ScrollLock: 'ScrollLock', PrintScreen: 'PrintScreen', Pause: 'Pause', ContextMenu: 'Menu',
	NumpadMultiply: 'NumMultiply', NumpadAdd: 'NumAdd', NumpadSubtract: 'NumSubtract',
	NumpadDecimal: 'NumDecimal', NumpadDivide: 'NumDivide',
	AudioVolumeMute: 'VolumeMute', AudioVolumeDown: 'VolumeDown', AudioVolumeUp: 'VolumeUp',
	MediaTrackNext: 'MediaNext', MediaTrackPrevious: 'MediaPrev', MediaStop: 'MediaStop',
	MediaPlayPause: 'MediaPlay',
	Semicolon: ';', Equal: '=', Comma: ',', Minus: '-', Period: '.', Slash: '/',
	Backquote: '`', BracketLeft: '[', Backslash: '\\', BracketRight: ']', Quote: "'"
};

/** Name of the physical key in a KeyboardEvent, in Automata's vocabulary. */
export function keyFromEvent(e: KeyboardEvent): string | null {
	const code = e.code;
	if (CODE_NAMES[code]) return CODE_NAMES[code];
	let m = /^Key([A-Z])$/.exec(code);
	if (m) return m[1];
	m = /^Digit(\d)$/.exec(code);
	if (m) return m[1];
	m = /^Numpad(\d)$/.exec(code);
	if (m) return `Num${m[1]}`;
	m = /^F(\d{1,2})$/.exec(code);
	if (m) return `F${m[1]}`;
	return null;
}

/**
 * The combo a key press represents, for "press the keys you want" fields. Returns null
 * while only modifiers are down, so the user can build Ctrl+Shift+… naturally.
 */
export function comboFromEvent(e: KeyboardEvent): string | null {
	const key = keyFromEvent(e);
	if (!key || isModifier(key)) return null;
	const parts: string[] = [];
	if (e.ctrlKey) parts.push('Ctrl');
	if (e.altKey) parts.push('Alt');
	if (e.shiftKey) parts.push('Shift');
	if (e.metaKey) parts.push('Win');
	parts.push(key);
	const r = parseCombo(parts.join('+'));
	return r.ok ? r.combo : null;
}
