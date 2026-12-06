<script lang="ts">
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import { locale } from '$lib/locale';

	const { value, onInput, onSearch } = $props<{
		value: string;
		onInput: (query: string) => void;
		onSearch: (query: string) => void;
	}>();

	const handleInput = (event: Event) => {
		const input = event.target as HTMLInputElement;
		const newValue = input.value;
		onInput(newValue);
	};

	const handleKeyDown = (event: KeyboardEvent) => {
		if (event.key === 'Enter') {
			event.preventDefault();
			onSearch(value);
		}
	};
</script>

<div class="search">
	<div class="icon" aria-hidden="true"><SearchIcon width="18px" height="18px" /></div>
	<!-- svelte-ignore a11y_autofocus -->
	<input
		type="search"
		data-testid="search-input"
		placeholder={locale.searchPrompt()}
		autofocus
		{value}
		oninput={handleInput}
		onkeydown={handleKeyDown}
	/>
</div>

<style>
	div.search {
		display: flex;
		flex-direction: row;
		align-items: center;
		width: 100%;
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		background-color: var(--input-bg);
		box-sizing: border-box;

		&:focus-within {
			border-color: var(--color-border-focus);
		}
	}

	.icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		padding-left: var(--space-sm);
		color: var(--color-text-muted);
	}

	input {
		flex: 1;
		min-width: 0;
		padding: var(--space-sm);
		border: none;
		background-color: transparent;
		color: var(--color-text);
		line-height: 1.25em;
		outline: none;
	}
</style>
