import { writable, derived } from 'svelte/store';
import type { Item, Category, RecurringItem, WsMessage } from './types';
import { wsClient } from './ws';
import * as api from './api';

// Core stores
export const items = writable<Item[]>([]);
export const categories = writable<Category[]>([]);
export const recurring = writable<RecurringItem[]>([]);
export const loading = writable(true);
export const error = writable<string | null>(null);

// Derived store: items grouped by category
export const itemsByCategory = derived([items, categories], ([$items, $categories]) => {
	const unchecked = $items.filter((i) => !i.checked);
	const checked = $items.filter((i) => i.checked);

	const grouped: { category: Category | null; items: Item[] }[] = [];

	// Group unchecked items by category
	for (const cat of $categories) {
		const catItems = unchecked.filter((i) => i.category_id === cat.id);
		if (catItems.length > 0) {
			grouped.push({ category: cat, items: catItems });
		}
	}

	// Items without category
	const noCatItems = unchecked.filter((i) => i.category_id === null);
	if (noCatItems.length > 0) {
		grouped.push({ category: null, items: noCatItems });
	}

	return { grouped, checked };
});

// Handle WebSocket messages
function handleWsMessage(msg: WsMessage): void {
	switch (msg.type) {
		case 'full_sync':
			items.set(msg.items);
			categories.set(msg.categories);
			loading.set(false);
			break;

		case 'item_added':
			items.update((list) => [...list, msg.item]);
			break;

		case 'item_updated':
			items.update((list) => list.map((i) => (i.id === msg.item.id ? msg.item : i)));
			break;

		case 'item_deleted':
			items.update((list) => list.filter((i) => i.id !== msg.id));
			break;

		case 'items_cleared':
			items.update((list) => list.filter((i) => !msg.ids.includes(i.id)));
			break;
	}
}

// Initialize connection and load data
export async function init(): Promise<void> {
	loading.set(true);
	error.set(null);

	// Subscribe to WebSocket messages
	wsClient.subscribe(handleWsMessage);

	try {
		// Connect WebSocket (will send full_sync on connect)
		wsClient.connect();

		// Also load recurring items via REST
		const recurringItems = await api.listRecurring();
		recurring.set(recurringItems);
	} catch (e) {
		error.set(e instanceof Error ? e.message : 'Failed to connect');
		loading.set(false);
	}
}

// Cleanup
export function cleanup(): void {
	wsClient.disconnect();
}
