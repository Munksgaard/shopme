<script lang="ts">
	import { items, categories, itemsByCategory, recurring, loading, error } from '$lib/stores';
	import * as api from '$lib/api';
	import type { Category } from '$lib/types';

	let newItemName = '';
	let selectedCategory: number | null = null;
	let newItemQuantity = '';
	let showAddForm = false;
	let showRecurring = false;
	let saveAsFavorite = false;

	async function addItem(e: Event) {
		e.preventDefault();
		if (!newItemName.trim()) return;

		const name = newItemName.trim();
		const quantity = newItemQuantity.trim() || null;

		try {
			await api.createItem({
				name,
				category_id: selectedCategory,
				quantity
			});

			// Also save as favorite if checkbox is checked
			if (saveAsFavorite) {
				const newRecurring = await api.createRecurring({
					name,
					category_id: selectedCategory,
					default_quantity: quantity
				});
				recurring.update(list => [...list, newRecurring]);
			}

			newItemName = '';
			newItemQuantity = '';
			selectedCategory = null;
			saveAsFavorite = false;
			showAddForm = false;
		} catch (e) {
			console.error('Failed to add item:', e);
		}
	}

	async function toggleItem(id: number, checked: boolean) {
		try {
			await api.updateItem(id, { checked: !checked });
		} catch (e) {
			console.error('Failed to toggle item:', e);
		}
	}

	async function deleteItem(id: number) {
		try {
			await api.deleteItem(id);
		} catch (e) {
			console.error('Failed to delete item:', e);
		}
	}

	async function clearChecked() {
		try {
			await api.deleteCheckedItems();
		} catch (e) {
			console.error('Failed to clear checked items:', e);
		}
	}

	async function addFromRecurring(id: number) {
		try {
			await api.addRecurringToList(id);
		} catch (e) {
			console.error('Failed to add recurring item:', e);
		}
	}

	function getCategoryName(categoryId: number | null): string {
		if (categoryId === null) return 'Other';
		const cat = $categories.find((c) => c.id === categoryId);
		return cat?.name ?? 'Other';
	}
</script>

<svelte:head>
	<title>ShopMe - Grocery List</title>
</svelte:head>

<div class="max-w-lg mx-auto pb-24">
	<!-- Header -->
	<header class="sticky top-0 bg-indigo-600 text-white p-4 shadow-lg z-10">
		<div class="flex items-center justify-between">
			<h1 class="text-xl font-bold">ShopMe</h1>
			<div class="flex gap-2">
				<button
					class="p-2 hover:bg-indigo-700 rounded-lg transition-colors"
					onclick={() => (showRecurring = !showRecurring)}
					title="Favorites"
				>
					<svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path
							stroke-linecap="round"
							stroke-linejoin="round"
							stroke-width="2"
							d="M4.318 6.318a4.5 4.5 0 000 6.364L12 20.364l7.682-7.682a4.5 4.5 0 00-6.364-6.364L12 7.636l-1.318-1.318a4.5 4.5 0 00-6.364 0z"
						/>
					</svg>
				</button>
			</div>
		</div>
	</header>

	{#if $loading}
		<div class="flex items-center justify-center h-64">
			<div class="animate-spin rounded-full h-12 w-12 border-4 border-indigo-600 border-t-transparent"></div>
		</div>
	{:else if $error}
		<div class="p-4 m-4 bg-red-100 text-red-700 rounded-lg">
			{$error}
		</div>
	{:else}
		<!-- Recurring Items Panel -->
		{#if showRecurring}
			<div class="bg-amber-50 border-b border-amber-200 p-4">
				<h2 class="font-semibold text-amber-800 mb-3">Quick Add Favorites</h2>
				{#if $recurring.length === 0}
					<p class="text-amber-600 text-sm">No favorites yet. Add items to your list first!</p>
				{:else}
					<div class="flex flex-wrap gap-2">
						{#each $recurring as item}
							<button
								class="px-3 py-1.5 bg-white border border-amber-300 rounded-full text-sm hover:bg-amber-100 transition-colors"
								onclick={() => addFromRecurring(item.id)}
							>
								{item.name}
								{#if item.default_quantity}
									<span class="text-amber-600">({item.default_quantity})</span>
								{/if}
							</button>
						{/each}
					</div>
				{/if}
			</div>
		{/if}

		<!-- Item List -->
		<div class="p-4 space-y-6">
			{#each $itemsByCategory.grouped as group}
				<section>
					<h2 class="text-sm font-semibold text-gray-500 uppercase tracking-wide mb-2">
						{group.category?.name ?? 'Uncategorized'}
					</h2>
					<ul class="space-y-2">
						{#each group.items as item}
							<li class="flex items-center gap-3 bg-white rounded-lg p-3 shadow-sm">
								<button
									class="checkbox-custom flex-shrink-0"
									class:checked={item.checked}
									onclick={() => toggleItem(item.id, item.checked)}
								>
									{#if item.checked}
										<svg class="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
											<path
												fill-rule="evenodd"
												d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z"
												clip-rule="evenodd"
											/>
										</svg>
									{/if}
								</button>
								<div class="flex-1 min-w-0">
									<span class="block truncate" class:line-through={item.checked} class:text-gray-400={item.checked}>
										{item.name}
									</span>
									{#if item.quantity}
										<span class="text-sm text-gray-500">{item.quantity}</span>
									{/if}
								</div>
								<button
									class="p-2 text-gray-400 hover:text-red-500 transition-colors"
									onclick={() => deleteItem(item.id)}
								>
									<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
										<path
											stroke-linecap="round"
											stroke-linejoin="round"
											stroke-width="2"
											d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
										/>
									</svg>
								</button>
							</li>
						{/each}
					</ul>
				</section>
			{/each}

			<!-- Checked Items -->
			{#if $itemsByCategory.checked.length > 0}
				<section>
					<div class="flex items-center justify-between mb-2">
						<h2 class="text-sm font-semibold text-gray-500 uppercase tracking-wide">
							Checked ({$itemsByCategory.checked.length})
						</h2>
						<button class="text-sm text-red-500 hover:text-red-700" onclick={clearChecked}>
							Clear all
						</button>
					</div>
					<ul class="space-y-2 opacity-60">
						{#each $itemsByCategory.checked as item}
							<li class="flex items-center gap-3 bg-white rounded-lg p-3 shadow-sm">
								<button
									class="checkbox-custom checked flex-shrink-0"
									onclick={() => toggleItem(item.id, item.checked)}
								>
									<svg class="w-4 h-4 text-white" fill="currentColor" viewBox="0 0 20 20">
										<path
											fill-rule="evenodd"
											d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z"
											clip-rule="evenodd"
										/>
									</svg>
								</button>
								<span class="flex-1 line-through text-gray-400 truncate">{item.name}</span>
								<button
									class="p-2 text-gray-400 hover:text-red-500 transition-colors"
									onclick={() => deleteItem(item.id)}
								>
									<svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
										<path
											stroke-linecap="round"
											stroke-linejoin="round"
											stroke-width="2"
											d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
										/>
									</svg>
								</button>
							</li>
						{/each}
					</ul>
				</section>
			{/if}

			<!-- Empty state -->
			{#if $items.length === 0}
				<div class="text-center py-12">
					<svg class="w-16 h-16 mx-auto text-gray-300 mb-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
						<path
							stroke-linecap="round"
							stroke-linejoin="round"
							stroke-width="2"
							d="M3 3h2l.4 2M7 13h10l4-8H5.4M7 13L5.4 5M7 13l-2.293 2.293c-.63.63-.184 1.707.707 1.707H17m0 0a2 2 0 100 4 2 2 0 000-4zm-8 2a2 2 0 11-4 0 2 2 0 014 0z"
						/>
					</svg>
					<p class="text-gray-500">Your shopping list is empty</p>
					<p class="text-gray-400 text-sm">Tap the + button to add items</p>
				</div>
			{/if}
		</div>
	{/if}

	<!-- Add Item FAB -->
	<button
		class="fixed bottom-6 right-6 w-14 h-14 bg-indigo-600 text-white rounded-full shadow-lg flex items-center justify-center hover:bg-indigo-700 transition-colors z-20"
		onclick={() => (showAddForm = true)}
	>
		<svg class="w-8 h-8" fill="none" stroke="currentColor" viewBox="0 0 24 24">
			<path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
		</svg>
	</button>

	<!-- Add Item Modal -->
	{#if showAddForm}
		<div class="fixed inset-0 bg-black/50 z-30 flex items-end" onclick={() => (showAddForm = false)}>
			<form
				class="w-full bg-white rounded-t-2xl p-6 space-y-4"
				onclick={(e) => e.stopPropagation()}
				onsubmit={addItem}
			>
				<h2 class="text-lg font-semibold">Add Item</h2>

				<div>
					<label for="item-name" class="block text-sm font-medium text-gray-700 mb-1">Item name</label>
					<input
						id="item-name"
						type="text"
						bind:value={newItemName}
						placeholder="e.g., Milk"
						class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
						autofocus
					/>
				</div>

				<div class="flex gap-4">
					<div class="flex-1">
						<label for="category" class="block text-sm font-medium text-gray-700 mb-1">Category</label>
						<select
							id="category"
							bind:value={selectedCategory}
							class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
						>
							<option value={null}>Select category</option>
							{#each $categories as cat}
								<option value={cat.id}>{cat.name}</option>
							{/each}
						</select>
					</div>

					<div class="w-24">
						<label for="quantity" class="block text-sm font-medium text-gray-700 mb-1">Qty</label>
						<input
							id="quantity"
							type="text"
							bind:value={newItemQuantity}
							placeholder="e.g., 2"
							class="w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-indigo-500 focus:border-transparent"
						/>
					</div>
				</div>

				<label class="flex items-center gap-3 cursor-pointer">
					<input
						type="checkbox"
						bind:checked={saveAsFavorite}
						class="w-5 h-5 rounded border-gray-300 text-indigo-600 focus:ring-indigo-500"
					/>
					<span class="text-sm text-gray-700">Save as favorite for quick add</span>
				</label>

				<div class="flex gap-3 pt-2">
					<button
						type="button"
						class="flex-1 px-4 py-3 border border-gray-300 rounded-lg text-gray-700 hover:bg-gray-50 transition-colors"
						onclick={() => (showAddForm = false)}
					>
						Cancel
					</button>
					<button
						type="submit"
						class="flex-1 px-4 py-3 bg-indigo-600 text-white rounded-lg hover:bg-indigo-700 transition-colors"
					>
						Add Item
					</button>
				</div>
			</form>
		</div>
	{/if}
</div>
