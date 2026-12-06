<script lang="ts">
	/**
	 * This is a complex component that implements text input for
	 * tree species, including autocomplete based on the API vocabulary,
	 * and a history of recent inputs, also backed by the API.
	 */

	import ClockIcon from '$lib/icons/ClockIcon.svelte';
	import { locale } from '$lib/locale';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import { onMount } from 'svelte';
	import { speciesInputLocale } from './SpeciesInput.lang';
	import { SpeciesInputLogic } from './SpeciesInput.svelte.ts';

	const {
		value = '',
		nosuggestions = false,
		onChange
	}: {
		value?: string | null;
		nosuggestions?: boolean;
		onChange: (value: string) => void;
	} = $props();

	const componentState = new SpeciesInputLogic();
	let containerEl: HTMLDivElement | undefined = $state(undefined);

	onMount(() => {
		if (!nosuggestions) {
			componentState.loadSuggested();
		}
	});

	$effect(() => {
		componentState.syncValue(value);
	});
</script>

<svelte:window
	onclick={(e) => componentState.handleWindowClick(e, containerEl)}
	onkeydown={componentState.handleWindowKeydown}
/>

<FormElement label={locale.speciesLabel()} hint={locale.speciesHint()}>
	<div class="species-input" bind:this={containerEl}>
		<div class="input-wrap" class:drop={componentState.showDropdown}>
			<input
				type="text"
				autocomplete="off"
				readonly={componentState.showRecent}
				value={componentState.currentValue}
				placeholder={locale.speciesPrompt()}
				oninput={componentState.handleInput}
				onfocusout={componentState.handleFocusOut}
				onchange={(e) => componentState.handleChange(e, onChange)}
			/>

			{#if !nosuggestions && componentState.suggested.length > 0}
				<button
					type="button"
					class="clock-btn"
					class:active={componentState.showRecent}
					aria-label={speciesInputLocale.recentSpecies()}
					aria-expanded={componentState.showRecent}
					onclick={componentState.toggleRecent}
				>
					<span class="clock-icon" aria-hidden="true">
						<ClockIcon />
					</span>
				</button>
			{/if}
		</div>

		{#if componentState.showOptions && componentState.options.length > 0}
			<ul class="options" aria-label="suggestions">
				{#each componentState.options as option (option.name)}
					<li>
						<button
							type="button"
							class="option"
							onclick={(e) => componentState.handleOptionClick(e, option.name, onChange)}
						>
							{option.name} <small>~ {option.local}</small>
						</button>
					</li>
				{/each}
			</ul>
		{/if}

		{#if !nosuggestions && componentState.showRecent && componentState.suggested.length > 0}
			<ul class="options" role="listbox" aria-label={speciesInputLocale.recentSpecies()}>
				{#each componentState.suggested as option (option)}
					<li>
						<button
							type="button"
							role="option"
							aria-selected={option === componentState.currentValue}
							class="option"
							class:selected={option === componentState.currentValue}
							onclick={() => componentState.handleSuggestionClick(option, onChange)}
						>
							{option}
						</button>
					</li>
				{/each}
			</ul>
		{/if}
	</div>
</FormElement>

<style>
	.species-input {
		width: 100%;
	}

	.input-wrap {
		display: flex;
		align-items: center;
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		background-color: var(--input-bg);
		box-sizing: border-box;

		&:focus-within {
			border-color: var(--color-border-focus);
		}

		&.drop {
			border-bottom-left-radius: 0;
			border-bottom-right-radius: 0;
		}
	}

	.species-input .input-wrap input {
		flex: 1;
		min-width: 0;
		border: none;
		border-radius: 0;
		background-color: transparent;
		padding: var(--space-sm);
		color: var(--color-text);
		outline: none;
		line-height: 1.25em;
	}

	.clock-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex-shrink: 0;
		padding: var(--space-sm);
		border: none;
		background: transparent;
		color: var(--color-text-muted);
		cursor: pointer;

		&:hover,
		&.active {
			color: var(--color-text);
		}
	}

	.clock-icon {
		display: inline-flex;
		width: 1.15em;
		height: 1.15em;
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

	small {
		opacity: 0.5;
	}
</style>
