<script lang="ts">
	import ChevronDownIcon from '$lib/icons/ChevronDownIcon.svelte';
	import ChevronUpIcon from '$lib/icons/ChevronUpIcon.svelte';
	import { locale } from '$lib/locale';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import { StateInputLogic } from './StateInput.svelte.ts';

	const {
		value,
		label = true,
		onChange
	}: {
		value: string;
		label?: boolean;
		onChange: (value: string) => void;
	} = $props();

	const componentState = new StateInputLogic();

	const states = [
		{ id: 'unknown', label: locale.stateUnknown() },
		{ id: 'alive', label: locale.stateAlive() },
		{ id: 'dead', label: locale.stateDead() },
		{ id: 'gone', label: locale.stateGone() },
		{ id: 'stump', label: locale.stateStump() },
		{ id: 'replaced', label: locale.stateReplaced() },
		{ id: 'error', label: locale.stateError() }
	];

	const currentLabel = $derived(states.find((s) => s.id === value)?.label ?? value);
</script>

<FormElement label={label ? locale.stateLabel() : undefined}>
	<div class="state-select">
		<button
			type="button"
			class="trigger"
			class:drop={componentState.open}
			aria-expanded={componentState.open}
			aria-label={!label ? locale.stateLabel() : undefined}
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
			<ul class="options" role="listbox" aria-label={locale.stateLabel()}>
				{#each states as state (state.id)}
					<li>
						<button
							type="button"
							role="option"
							aria-selected={state.id === value}
							class="option"
							class:selected={state.id === value}
							onclick={() => componentState.select(state.id, onChange)}
						>
							{state.label}
						</button>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</FormElement>

<style>
	.state-select {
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
