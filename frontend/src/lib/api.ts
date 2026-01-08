import type { Item, Category, RecurringItem, CreateItem, UpdateItem } from './types';

const API_BASE = '/api';

async function fetchJson<T>(url: string, options?: RequestInit): Promise<T> {
	const res = await fetch(`${API_BASE}${url}`, {
		...options,
		headers: {
			'Content-Type': 'application/json',
			...options?.headers
		}
	});

	if (!res.ok) {
		const text = await res.text();
		throw new Error(text || `HTTP ${res.status}`);
	}

	if (res.status === 204) {
		return undefined as T;
	}

	return res.json();
}

// Items
export async function listItems(): Promise<Item[]> {
	return fetchJson<Item[]>('/items');
}

export async function createItem(item: CreateItem): Promise<Item> {
	return fetchJson<Item>('/items', {
		method: 'POST',
		body: JSON.stringify(item)
	});
}

export async function updateItem(id: number, update: UpdateItem): Promise<Item> {
	return fetchJson<Item>(`/items/${id}`, {
		method: 'PATCH',
		body: JSON.stringify(update)
	});
}

export async function deleteItem(id: number): Promise<void> {
	return fetchJson<void>(`/items/${id}`, { method: 'DELETE' });
}

export async function deleteCheckedItems(): Promise<void> {
	return fetchJson<void>('/items/checked', { method: 'DELETE' });
}

// Categories
export async function listCategories(): Promise<Category[]> {
	return fetchJson<Category[]>('/categories');
}

export async function createCategory(name: string, sort_order?: number): Promise<Category> {
	return fetchJson<Category>('/categories', {
		method: 'POST',
		body: JSON.stringify({ name, sort_order })
	});
}

// Recurring Items
export async function listRecurring(): Promise<RecurringItem[]> {
	return fetchJson<RecurringItem[]>('/recurring');
}

export async function createRecurring(item: {
	name: string;
	category_id?: number | null;
	default_quantity?: string | null;
}): Promise<RecurringItem> {
	return fetchJson<RecurringItem>('/recurring', {
		method: 'POST',
		body: JSON.stringify(item)
	});
}

export async function addRecurringToList(id: number): Promise<Item> {
	return fetchJson<Item>(`/recurring/${id}/add`, { method: 'POST' });
}

export async function deleteRecurring(id: number): Promise<void> {
	return fetchJson<void>(`/recurring/${id}`, { method: 'DELETE' });
}
