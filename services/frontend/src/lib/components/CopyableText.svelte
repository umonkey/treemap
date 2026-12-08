<script lang="ts">
	import CopyIcon from '$lib/icons/CopyIcon.svelte';
	import { CopyableTextState } from './CopyableText.svelte.ts';

	const { value, title }: { value: string; title: string } = $props();

	const state = new CopyableTextState();
</script>

<button type="button" class="copyable" {title} aria-label={title} onclick={() => state.copy(value)}>
	<span class="value">{value}</span>
	<CopyIcon />
</button>

<style>
	.copyable {
		display: inline-flex;
		align-items: center;
		gap: var(--space-sm);
		padding: 0 var(--space-2xs);
		border: none;
		border-radius: var(--radius-sm);
		background: none;
		color: inherit;
		font: inherit;
		font-size: var(--text-xs);
		text-align: right;
		cursor: pointer;
	}

	.copyable:hover {
		background-color: var(--color-surface-2);
	}

	.copyable:focus-visible {
		outline: 2px solid var(--color-border-focus);
		outline-offset: 2px;
	}

	.value {
		font-family: monospace;
	}

	.copyable :global(svg) {
		flex-shrink: 0;
		width: 0.75rem;
		height: 0.75rem;
		opacity: 0.75;
	}
</style>
