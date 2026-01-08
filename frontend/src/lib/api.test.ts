import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import * as api from './api';

// Mock global fetch
const mockFetch = vi.fn();
global.fetch = mockFetch;

beforeEach(() => {
	mockFetch.mockReset();
});

afterEach(() => {
	vi.restoreAllMocks();
});

describe('API Client', () => {
	describe('listItems', () => {
		it('should fetch items from /api/items', async () => {
			const mockItems = [
				{ id: 1, name: 'Milk', category_id: 2, quantity: '1 gallon', checked: false, created_at: '2024-01-01' }
			];
			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(mockItems)
			});

			const result = await api.listItems();

			expect(mockFetch).toHaveBeenCalledWith('/api/items', expect.objectContaining({
				headers: { 'Content-Type': 'application/json' }
			}));
			expect(result).toEqual(mockItems);
		});

		it('should throw on HTTP error', async () => {
			mockFetch.mockResolvedValueOnce({
				ok: false,
				status: 500,
				text: () => Promise.resolve('Internal Server Error')
			});

			await expect(api.listItems()).rejects.toThrow('Internal Server Error');
		});
	});

	describe('createItem', () => {
		it('should POST new item to /api/items', async () => {
			const newItem = { name: 'Eggs', category_id: 2, quantity: '12' };
			const createdItem = { id: 1, ...newItem, checked: false, created_at: '2024-01-01' };

			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(createdItem)
			});

			const result = await api.createItem(newItem);

			expect(mockFetch).toHaveBeenCalledWith('/api/items', expect.objectContaining({
				method: 'POST',
				body: JSON.stringify(newItem)
			}));
			expect(result).toEqual(createdItem);
		});
	});

	describe('updateItem', () => {
		it('should PATCH item at /api/items/:id', async () => {
			const update = { checked: true };
			const updatedItem = { id: 1, name: 'Milk', category_id: 2, quantity: '1 gallon', checked: true, created_at: '2024-01-01' };

			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(updatedItem)
			});

			const result = await api.updateItem(1, update);

			expect(mockFetch).toHaveBeenCalledWith('/api/items/1', expect.objectContaining({
				method: 'PATCH',
				body: JSON.stringify(update)
			}));
			expect(result).toEqual(updatedItem);
		});
	});

	describe('deleteItem', () => {
		it('should DELETE item at /api/items/:id', async () => {
			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 204
			});

			await api.deleteItem(1);

			expect(mockFetch).toHaveBeenCalledWith('/api/items/1', expect.objectContaining({
				method: 'DELETE'
			}));
		});
	});

	describe('deleteCheckedItems', () => {
		it('should DELETE /api/items/checked', async () => {
			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 204
			});

			await api.deleteCheckedItems();

			expect(mockFetch).toHaveBeenCalledWith('/api/items/checked', expect.objectContaining({
				method: 'DELETE'
			}));
		});
	});

	describe('listCategories', () => {
		it('should fetch categories from /api/categories', async () => {
			const mockCategories = [
				{ id: 1, name: 'Produce', sort_order: 1 },
				{ id: 2, name: 'Dairy', sort_order: 2 }
			];
			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(mockCategories)
			});

			const result = await api.listCategories();

			expect(result).toEqual(mockCategories);
		});
	});

	describe('createCategory', () => {
		it('should POST new category to /api/categories', async () => {
			const newCategory = { id: 11, name: 'Custom', sort_order: 50 };

			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(newCategory)
			});

			const result = await api.createCategory('Custom', 50);

			expect(mockFetch).toHaveBeenCalledWith('/api/categories', expect.objectContaining({
				method: 'POST',
				body: JSON.stringify({ name: 'Custom', sort_order: 50 })
			}));
			expect(result).toEqual(newCategory);
		});
	});

	describe('listRecurring', () => {
		it('should fetch recurring items from /api/recurring', async () => {
			const mockRecurring = [
				{ id: 1, name: 'Weekly Milk', category_id: 2, default_quantity: '1 gallon', use_count: 5 }
			];
			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(mockRecurring)
			});

			const result = await api.listRecurring();

			expect(result).toEqual(mockRecurring);
		});
	});

	describe('createRecurring', () => {
		it('should POST new recurring item to /api/recurring', async () => {
			const newRecurring = { name: 'Weekly Bread', category_id: 4, default_quantity: '1 loaf' };
			const created = { id: 1, ...newRecurring, use_count: 0 };

			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(created)
			});

			const result = await api.createRecurring(newRecurring);

			expect(mockFetch).toHaveBeenCalledWith('/api/recurring', expect.objectContaining({
				method: 'POST',
				body: JSON.stringify(newRecurring)
			}));
			expect(result).toEqual(created);
		});
	});

	describe('addRecurringToList', () => {
		it('should POST to /api/recurring/:id/add', async () => {
			const addedItem = { id: 1, name: 'Weekly Bread', category_id: 4, quantity: '1 loaf', checked: false, created_at: '2024-01-01' };

			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 200,
				json: () => Promise.resolve(addedItem)
			});

			const result = await api.addRecurringToList(1);

			expect(mockFetch).toHaveBeenCalledWith('/api/recurring/1/add', expect.objectContaining({
				method: 'POST'
			}));
			expect(result).toEqual(addedItem);
		});
	});

	describe('deleteRecurring', () => {
		it('should DELETE recurring item at /api/recurring/:id', async () => {
			mockFetch.mockResolvedValueOnce({
				ok: true,
				status: 204
			});

			await api.deleteRecurring(1);

			expect(mockFetch).toHaveBeenCalledWith('/api/recurring/1', expect.objectContaining({
				method: 'DELETE'
			}));
		});
	});
});
