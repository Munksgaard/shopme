export interface Category {
	id: number;
	name: string;
	sort_order: number;
}

export interface Item {
	id: number;
	name: string;
	category_id: number | null;
	quantity: string | null;
	checked: boolean;
	created_at: string;
}

export interface RecurringItem {
	id: number;
	name: string;
	category_id: number | null;
	default_quantity: string | null;
	use_count: number;
}

export interface CreateItem {
	name: string;
	category_id?: number | null;
	quantity?: string | null;
}

export interface UpdateItem {
	name?: string;
	category_id?: number | null;
	quantity?: string | null;
	checked?: boolean;
}

export type WsMessage =
	| { type: 'item_added'; item: Item }
	| { type: 'item_updated'; item: Item }
	| { type: 'item_deleted'; id: number }
	| { type: 'items_cleared'; ids: number[] }
	| { type: 'full_sync'; items: Item[]; categories: Category[] };
