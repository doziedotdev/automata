// The rule for naming a macro: used by every way of renaming, so they cannot disagree.

export type NameCheck = { ok: true; name: string } | { ok: false; error: string };

/**
 * Check a typed name for macro `id`. Leading and trailing whitespace is dropped; the name
 * must not be empty and must not match another macro's name, ignoring case.
 */
export function checkName(raw: string, macros: readonly { id: string; name: string }[], id: string): NameCheck {
	const name = raw.trim();
	if (!name) return { ok: false, error: 'A macro needs a name.' };
	const clash = macros.find((m) => m.id !== id && m.name.trim().toLowerCase() === name.toLowerCase());
	if (clash) return { ok: false, error: `Another macro is already called “${clash.name}”.` };
	return { ok: true, name };
}
