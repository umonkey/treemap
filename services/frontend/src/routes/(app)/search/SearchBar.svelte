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
		height: 36px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background-color: var(--surface-solid);
		box-sizing: border-box;

		&:focus-within {
			border-color: var(--accent);
			box-shadow: 0 0 0 2px var(--accent-soft);
		}
	}

	.icon {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		padding-left: 10px;
		color: var(--text-muted);
	}

	input {
		flex: 1;
		min-width: 0;
		height: 100%;
		padding: 0 10px;
		border: none;
		background-color: transparent;
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.2;
		outline: none;

		&::placeholder {
			color: var(--text-muted);
		}
	}

	@media screen and (max-width: 767px) {
		div.search {
			height: 44px;
		}
	}
</style>
