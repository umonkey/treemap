<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { locale as appLocale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { TREE_CONTEXT_KEY, type TreeLayoutState } from '../layout.svelte.ts';
	import { ObservationsPage, type ObservationField } from './page.svelte';

	const layoutState = getContext<TreeLayoutState>(TREE_CONTEXT_KEY);
	const pageState = new ObservationsPage();

	const id = $derived(page.params.id);

	$effect(() => {
		if (id) {
			pageState.reload(id);
		}
	});

	const fields: { id: ObservationField; label: string }[] = [
		{ id: 'bark_damage', label: appLocale.observationBarkDamage() },
		{ id: 'dry_branches', label: appLocale.observationDryBranches() },
		{ id: 'leaking', label: appLocale.observationLeaking() },
		{ id: 'root_damage', label: appLocale.observationRootDamage() },
		{ id: 'open_roots', label: appLocale.observationOpenRoots() },
		{ id: 'bug_holes', label: appLocale.observationBugHoles() },
		{ id: 'topping', label: appLocale.observationTopping() },
		{ id: 'fungal_bodies', label: appLocale.observationFungalBodies() },
		{ id: 'vfork', label: appLocale.observationVfork() },
		{ id: 'cavities', label: appLocale.observationCavities() },
		{ id: 'inclined', label: appLocale.observationInclined() },
		{ id: 'vines', label: appLocale.observationVines() },
		{ id: 'nests', label: appLocale.observationNests() },
		{ id: 'nesting_boxes', label: appLocale.observationNestingBoxes() }
	];
</script>

<AuthWrapper>
	<div class="checks-grid">
		{#each fields as field (field.id)}
			<div class="toggle-row" class:disabled={pageState.loading || !authStore.isAuthenticated}>
				<input
					id={field.id}
					type="checkbox"
					aria-label={field.label}
					disabled={pageState.loading || !authStore.isAuthenticated}
					checked={pageState.observation[field.id]}
					onchange={(event) => {
						const value = event.currentTarget.checked;
						pageState.observation[field.id] = value;
						pageState.handleChange(field.id, value);
						layoutState.observations = { ...pageState.observation };
					}}
				/>
				<span class="toggle-label">{field.label}</span>
			</div>
		{/each}
	</div>
</AuthWrapper>

<style>
	.checks-grid {
		display: grid;
		grid-template-columns: repeat(2, 1fr);
		gap: 0 8px;
	}

	.toggle-row {
		display: flex;
		align-items: center;
		justify-content: flex-start;
		gap: 7px;
		padding: 3px 4px;
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--text-primary);
	}

	.toggle-row:hover {
		background: var(--surface-hover);
	}

	.toggle-row input {
		flex: 0 0 auto;
		appearance: none;
		-webkit-appearance: none;
		width: 16px;
		height: 16px;
		margin: 0;
		border-radius: 4px;
		border: 1.5px solid var(--border-strong);
		background: var(--surface-solid);
		cursor: pointer;
		display: grid;
		place-items: center;
		transition:
			background 0.14s var(--ease-standard),
			border-color 0.14s var(--ease-standard);
	}

	.toggle-row input::after {
		content: '';
		width: 9px;
		height: 5px;
		border-left: 2px solid var(--text-inverse);
		border-bottom: 2px solid var(--text-inverse);
		transform: rotate(-45deg) translate(1px, -1px) scale(0);
		transition: transform 0.14s var(--ease-standard);
	}

	.toggle-row input:checked {
		background: var(--accent);
		border-color: var(--accent);
	}

	.toggle-row input:checked::after {
		transform: rotate(-45deg) translate(1px, -1px) scale(1);
	}

	.toggle-row input:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.toggle-row.disabled {
		opacity: 0.6;
		cursor: default;
	}

	.toggle-row input:disabled {
		cursor: default;
	}
</style>
