<script lang="ts">
	import '../app.css';
	import { onMount, onDestroy } from 'svelte';
	import { init, cleanup } from '$lib/stores';

	onMount(() => {
		init();
	});

	onDestroy(() => {
		cleanup();
	});
</script>

<div class="min-h-screen bg-gray-50">
	<slot />
</div>
