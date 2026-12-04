<script lang="ts">
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import type { ITree } from '$lib/types';

	const { tree } = $props<{
		tree: ITree;
	}>();

	const formatMeterValue = (value: number | null | undefined): string | null => {
		if (!value) {
			return null;
		}
		const v = value.toFixed(1);
		return v.endsWith('.0') ? v.slice(0, -2) : v;
	};

	const formatCentimeterValue = (value: number | null | undefined): string | null => {
		if (!value) {
			return null;
		}
		return Math.round(value * 100).toString();
	};

	type MetricCard = {
		label: string;
		value: string | null;
		unit: string | null;
		href: string | null;
		editLabel: string | null;
	};

	const cards = $derived<MetricCard[]>([
		{
			label: locale.propTotalHeight(),
			value: formatMeterValue(tree.height),
			unit: locale.unitMeters(),
			href: routes.treeHeight(tree.id),
			editLabel: locale.contextHeight()
		},
		{
			label: locale.propCrownBase(),
			value: null,
			unit: null,
			href: null,
			editLabel: null
		},
		{
			label: locale.propTrunkGirth(),
			value: formatCentimeterValue(tree.circumference),
			unit: locale.unitCentimeters(),
			href: routes.treeCircumference(tree.id),
			editLabel: locale.contextCircumference()
		},
		{
			label: locale.propCrownWidth(),
			value: formatMeterValue(tree.diameter),
			unit: locale.unitMeters(),
			href: routes.treeDiameter(tree.id),
			editLabel: locale.contextDiameter()
		}
	]);
</script>

<div class="properties-grid">
	{#each cards as card (card.label)}
		<div class="card">
			<span class="label">{card.label}</span>
			<div class="value-row">
				{#if card.value !== null}
					<span class="value">{card.value}</span>{#if card.unit}<span class="unit">{card.unit}</span
						>{/if}
				{:else}
					<span class="value empty">—</span>
				{/if}
			</div>
			{#if card.href}
				<a
					class="edit-btn"
					href={card.href}
					title={card.editLabel ?? locale.actionEdit()}
					aria-label={card.editLabel ?? locale.actionEdit()}
				>
					<EditIcon />
				</a>
			{/if}
		</div>
	{/each}
</div>

<style>
	.properties-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.75rem;
		box-sizing: border-box;
	}

	.card {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 4px;
		padding: 10px 12px;
		box-sizing: border-box;
		border: 1px solid var(--sep-color);
		border-radius: 0.5rem;
		background-color: transparent;
		min-width: 0;
	}

	.label {
		font-size: 0.75rem;
		line-height: 1.3;
		color: var(--text-color-inactive);
		padding-right: 22px;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.value-row {
		display: flex;
		align-items: baseline;
		gap: 4px;
	}

	.value {
		font-size: 1.25rem;
		font-weight: 700;
		line-height: 1.2;
		color: var(--text-color);

		&.empty {
			color: var(--text-color-inactive);
			font-weight: 500;
		}
	}

	.unit {
		font-size: 0.75rem;
		font-weight: 400;
		color: var(--text-color-inactive);
	}

	.edit-btn {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 20px;
		height: 20px;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--text-color-inactive);
		text-decoration: none;

		:global(svg) {
			width: 14px;
			height: 14px;
		}

		&:hover,
		&:focus-visible {
			color: var(--text-color);
		}
	}
</style>
