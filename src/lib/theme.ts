import { inTauri } from './api';
import type { Settings } from './types';

const query = typeof window !== 'undefined' ? window.matchMedia('(prefers-color-scheme: dark)') : null;

/** The OS theme. In Tauri the window knows it; the CSS media query can lag behind it in WebView2. */
async function systemIsDark(): Promise<boolean> {
	if (inTauri) {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		const t = await getCurrentWindow()
			.theme()
			.catch(() => null);
		if (t) return t === 'dark';
	}
	return query?.matches ?? true;
}

/** Apply the theme to the page and to the native title bar. */
export async function applyTheme(pref: Settings['theme']) {
	if (inTauri) {
		const { getCurrentWindow } = await import('@tauri-apps/api/window');
		// Reset to the system theme first, so theme() reports the OS rather than our override.
		await getCurrentWindow()
			.setTheme(pref === 'system' ? null : pref)
			.catch(() => {});
	}
	const dark = pref === 'dark' || (pref === 'system' && (await systemIsDark()));
	document.documentElement.dataset.theme = dark ? 'dark' : 'light';
}

/** Follow the system while the preference is "system". Returns an unsubscribe. */
export function followSystem(get: () => Settings['theme']): () => void {
	const handler = () => {
		if (get() === 'system') void applyTheme('system');
	};
	query?.addEventListener('change', handler);
	let unlisten: (() => void) | null = null;
	if (inTauri) {
		void import('@tauri-apps/api/window').then(async ({ getCurrentWindow }) => {
			unlisten = await getCurrentWindow().onThemeChanged(handler);
		});
	}
	return () => {
		query?.removeEventListener('change', handler);
		unlisten?.();
	};
}
