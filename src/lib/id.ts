const ALPHABET = 'abcdefghijkmnpqrstuvwxyz23456789';

/** Short random id, same alphabet as the Rust side's `model::new_id`. */
export function newId(): string {
	const bytes = crypto.getRandomValues(new Uint8Array(10));
	return Array.from(bytes, (b) => ALPHABET[b % ALPHABET.length]).join('');
}
