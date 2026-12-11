<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { locale as appLocale } from '$lib/locale';
	import { authStore } from '$lib/stores/authStore.svelte';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import CheckInput from '$lib/ui/check-input/CheckInput.svelte';
	import { TREE_CONTEXT_KEY, type TreeLayoutState } from '../layout.svelte.ts';
	import { locale } from './observations.lang';
	import { ObservationsPage, type ObservationField } from './page.svelte';

	const layoutState = getContext<TreeLayoutState>(TREE_CONTEXT_KEY);
	const pageState = new ObservationsPage();

	const id = $derived(page.params.id);

	$effect(() => {
		if (id) {
			pageState.reload(id);
		}
	});

	type ObservationCategory = 'defect' | 'ecology';

	const fields: { id: ObservationField; label: string; category: ObservationCategory }[] = [
		{ id: 'bark_damage', label: appLocale.observationBarkDamage(), category: 'defect' },
		{ id: 'dry_branches', label: appLocale.observationDryBranches(), category: 'defect' },
		{ id: 'leaking', label: appLocale.observationLeaking(), category: 'defect' },
		{ id: 'root_damage', label: appLocale.observationRootDamage(), category: 'defect' },
		{ id: 'open_roots', label: appLocale.observationOpenRoots(), category: 'defect' },
		{ id: 'bug_holes', label: appLocale.observationBugHoles(), category: 'defect' },
		{ id: 'topping', label: appLocale.observationTopping(), category: 'defect' },
		{ id: 'fungal_bodies', label: appLocale.observationFungalBodies(), category: 'defect' },
		{ id: 'vfork', label: appLocale.observationVfork(), category: 'defect' },
		{ id: 'cavities', label: appLocale.observationCavities(), category: 'defect' },
		{ id: 'inclined', label: appLocale.observationInclined(), category: 'defect' },
		{ id: 'vines', label: appLocale.observationVines(), category: 'ecology' },
		{ id: 'nests', label: appLocale.observationNests(), category: 'ecology' },
		{ id: 'nesting_boxes', label: appLocale.observationNestingBoxes(), category: 'ecology' }
	];
</script>

<AuthWrapper>
	<table class="observation-table">
		<tbody>
			{#each fields as field}
				<tr>
					<td class="checkbox-cell">
						<CheckInput
							id={field.id}
							disabled={pageState.loading || !authStore.isAuthenticated}
							bind:value={pageState.observation[field.id]}
							onChange={(value) => {
								pageState.handleChange(field.id, value);
								layoutState.observations = { ...pageState.observation };
							}}
						/>
					</td>
					<td class="label-cell">
						<label for={field.id}>{field.label}</label>
					</td>
					<td class="badge-cell">
						<span
							class="badge"
							class:defect={field.category === 'defect'}
							class:ecology={field.category === 'ecology'}
						>
							{field.category === 'defect' ? locale.defect() : locale.ecology()}
						</span>
					</td>
				</tr>
			{/each}
		</tbody>
	</table>
</AuthWrapper>

<style>
	.observation-table {
		width: 100%;
		border-collapse: collapse;

		tr {
			border: none;
		}

		td {
			padding: var(--space-xs) 0;
			vertical-align: middle;
		}
	}

	.checkbox-cell {
		width: 50px;
	}

	.label-cell {
		label {
			cursor: pointer;
			display: block;
			width: 100%;
		}
	}

	.badge-cell {
		text-align: right;
		white-space: nowrap;
	}

	.badge {
		display: inline-block;
		border-radius: var(--radius-round);
		font-size: var(--text-xs);
		font-weight: 500;
		padding: var(--space-2xs) var(--space-sm);
		white-space: nowrap;

		&.defect {
			background-color: color-mix(in srgb, var(--color-danger) 12%, transparent);
			color: var(--color-danger);
		}

		&.ecology {
			background-color: color-mix(in srgb, var(--color-success) 12%, transparent);
			color: var(--color-success);
		}
	}
</style>
