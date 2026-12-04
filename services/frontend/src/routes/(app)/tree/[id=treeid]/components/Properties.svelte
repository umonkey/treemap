<script lang="ts">
	import EditIcon from '$lib/icons/EditIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import type { ITree } from '$lib/types';

	const { tree }: { tree: ITree } = $props();

	type MetricPart = {
		value: string;
		unit: string | null;
	};

	type MetricCard = {
		label: string;
		parts: MetricPart[] | null;
		href: string | null;
		editLabel: string | null;
	};

	const formatMeterValue = (value: number | null | undefined): string | null => {
		if (!value) {
			return null;
		}
		const v = value.toFixed(1);
		return v.endsWith('.0') ? v.slice(0, -2) : v;
	};

	const formatMeterParts = (value: number | null | undefined): MetricPart[] | null => {
		const formatted = formatMeterValue(value);
		return formatted !== null ? [{ value: formatted, unit: locale.unitMeters() }] : null;
	};

	const formatGirthAndDiameter = (value: number | null | undefined): MetricPart[] | null => {
		if (!value) {
			return null;
		}
		const girthCm = Math.round(value * 100);
		const diamCm = Math.floor(girthCm / Math.PI);
		const unit = locale.unitCentimeters();
		return [
			{ value: girthCm.toString(), unit },
			{ value: diamCm.toString(), unit }
		];
	};

	const cards = $derived<MetricCard[]>([
		{
			label: locale.propTotalHeight(),
			parts: formatMeterParts(tree.height),
			href: routes.treeHeight(tree.id),
			editLabel: locale.contextHeight()
		},
		{
			label: locale.propCrownBase(),
			parts: null,
			href: null,
			editLabel: null
		},
		{
			label: locale.propTrunkGirth(),
			parts: formatGirthAndDiameter(tree.circumference),
			href: routes.treeCircumference(tree.id),
			editLabel: locale.contextCircumference()
		},
		{
			label: locale.propCrownWidth(),
			parts: formatMeterParts(tree.diameter),
			href: routes.treeDiameter(tree.id),
			editLabel: locale.contextDiameter()
		}
	]);
</script>

{#snippet cardContent(card: MetricCard)}
	<span class="label">{card.label}</span>
	<div class="value-row">
		{#if card.parts !== null}
			{#each card.parts as part, idx (idx)}
				{#if idx > 0}<span class="sep">/</span>{/if}<span class="value">{part.value}</span
				>{#if part.unit}<span class="unit">{part.unit}</span>{/if}
			{/each}
		{:else}
			<span class="value empty">—</span>
		{/if}
	</div>
{/snippet}

<div class="properties-grid">
	{#each cards as card (card.label)}
		{#if card.href}
			<a
				class="card card-link"
				href={card.href}
				title={card.editLabel ?? locale.actionEdit()}
				aria-label={card.editLabel ?? locale.actionEdit()}
			>
				{@render cardContent(card)}
				<span class="edit-icon" aria-hidden="true">
					<EditIcon />
				</span>
			</a>
		{:else}
			<div class="card">
				{@render cardContent(card)}
			</div>
		{/if}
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

	a.card-link {
		text-decoration: none;
		color: inherit;
		cursor: pointer;

		&:hover .edit-icon,
		&:focus-visible .edit-icon {
			color: var(--text-color);
		}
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

	.unit,
	.sep {
		font-size: 0.75rem;
		font-weight: 400;
		color: var(--text-color-inactive);
	}

	.edit-icon {
		position: absolute;
		top: 8px;
		right: 8px;
		width: 20px;
		height: 20px;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--text-color-inactive);

		:global(svg) {
			width: 14px;
			height: 14px;
		}
	}
</style>
