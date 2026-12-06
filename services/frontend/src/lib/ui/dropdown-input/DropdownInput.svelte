<script lang="ts">
	import ChevronDownIcon from '$lib/icons/ChevronDownIcon.svelte';
	import ChevronUpIcon from '$lib/icons/ChevronUpIcon.svelte';
	import { DropdownInputLogic, type DropdownOption } from './DropdownInput.svelte.ts';

	const {
		value,
		options,
		ariaLabel,
		onChange
	}: {
		value: string;
		options: DropdownOption[];
		ariaLabel?: string;
		onChange: (value: string) => void;
	} = $props();

	const componentState = new DropdownInputLogic();

	const currentLabel = $derived(options.find((o) => o.id === value)?.label ?? value);
</script>

<div class="dropdown-select">
	<button
		type="button"
		class="trigger"
		class:drop={componentState.open}
		aria-expanded={componentState.open}
		aria-label={ariaLabel}
		onclick={componentState.toggle}
	>
		<span class="value">{currentLabel}</span>
		<span class="icon" aria-hidden="true">
			{#if componentState.open}
				<ChevronUpIcon width="1em" height="1em" />
			{:else}
				<ChevronDownIcon width="1em" height="1em" />
			{/if}
		</span>
	</button>

	{#if componentState.open}
		<ul class="options" role="listbox" aria-label={ariaLabel}>
			{#each options as option (option.id)}
				<li>
					<button
						type="button"
						role="option"
						aria-selected={option.id === value}
						class="option"
						class:selected={option.id === value}
						onclick={() => componentState.select(option.id, onChange)}
					>
						{option.label}
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.dropdown-select {
		width: 100%;
	}

	.trigger {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--space-sm);
		width: 100%;
		padding: var(--space-sm);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		box-sizing: border-box;
		background-color: var(--input-bg);
		color: var(--color-text);
		line-height: 1.25em;
		text-align: left;
		cursor: pointer;
		outline: none;

		&:focus-visible {
			border-color: var(--color-border-focus);
		}

		&.drop {
			border-bottom-left-radius: 0;
			border-bottom-right-radius: 0;
		}
	}

	.icon {
		display: inline-flex;
		align-items: center;
		flex-shrink: 0;
		color: var(--color-text-muted);
	}

	.options {
		list-style-type: none;
		margin: 0;
		padding: 0;
		border: 1px solid var(--color-border);
		border-top: none;
		border-bottom-left-radius: var(--radius-md);
		border-bottom-right-radius: var(--radius-md);
		background-color: var(--input-bg);
		overflow: hidden;

		li:not(:last-child) {
			border-bottom: 1px solid var(--color-border);
		}
	}

	.option {
		display: block;
		width: 100%;
		padding: var(--space-sm);
		border: none;
		background: transparent;
		color: var(--color-text);
		line-height: 1.25em;
		text-align: left;
		cursor: pointer;

		&:hover,
		&.selected {
			background-color: var(--color-surface-2);
		}
	}
</style>
