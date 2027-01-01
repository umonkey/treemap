<script lang="ts">
	import type { Snippet } from 'svelte';
	import HelpButton from '../help-button/HelpButton.svelte';

	const { label, children, help, hint } = $props<{
		children: Snippet;
		label?: string;
		hint?: string;
		help?: string;
	}>();
</script>

<div class="form-element">
	<label>
		{#if label}
			<span>{label}</span>
		{/if}

		<div class="group">
			<div class="inner">
				{@render children()}
			</div>

			{#if help}
				<HelpButton {help} />
			{/if}
		</div>
	</label>

	{#if hint}
		<div class="hint">{hint}</div>
	{/if}
</div>

<style>
	.form-element {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);

		label {
			display: block;

			& > span {
				display: block;
				margin-bottom: var(--space-sm);
				color: var(--text-secondary);
				font-size: 11px;
				font-weight: 700;
			}
		}

		.group {
			display: flex;
			flex-direction: row;
			gap: var(--space-sm);

			.inner {
				flex-grow: 1;
			}
		}

		:global(input),
		:global(textarea),
		:global(select) {
			width: 100%;
			padding: var(--space-sm);
			border: 1px solid var(--color-border);
			border-radius: var(--radius-md);
			box-sizing: border-box;
			background-color: var(--input-bg);
			color: var(--color-text);
			font-family: inherit;
			font-size: var(--text-sm);
			font-weight: 400;
			outline: none;
			line-height: 1.25em;

			&:focus,
			&:focus-visible {
				border-color: var(--color-border-focus);
			}

			&:disabled {
				background-color: var(--disabled-input-bg);
				color: var(--disabled-input-fg);
			}
		}

		:global(textarea) {
			min-width: 100%;
			max-width: 100%;
			min-height: 100px;
			resize: vertical;
		}

		.hint {
			color: var(--color-text-muted);
			font-size: 0.85em;
			line-height: 125%;
			margin: 0;
		}
	}
</style>
