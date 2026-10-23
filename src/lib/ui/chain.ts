import type { Step } from '$lib/types';

/** Where the add menu inserts: after a step, at the end of a loop, or at the end. */
export type InsertAt = { after: string } | { inside: string } | { end: true };

/** What the chain container offers the cards inside it. */
export interface ChainContext {
	number(id: string): number;
	pointerDown(e: PointerEvent, step: Step): void;
	gripDown(e: PointerEvent, step: Step): void;
	openAdd(anchor: HTMLElement, at: InsertAt): void;
	remove(ids: string[]): void;
	dragging(id: string): boolean;
}
