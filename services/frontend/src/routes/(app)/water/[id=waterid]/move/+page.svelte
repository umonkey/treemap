<script lang="ts">
	import { getContext, onMount } from 'svelte';
	import { page } from '$app/state';
	import { locale } from '$lib/locale';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import TagIcon from '$lib/icons/TagIcon.svelte';
	import Ruler from '$lib/icons/Ruler.svelte';
	import '$lib/styles/variables.css';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from '../layout.svelte.ts';
	import { PageState } from './page.svelte';

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);

	const pageState = new PageState();
	pageState.onUpdated = layoutState.applyUpdate;

	const id = $derived(page.params.id as string);

	onMount(() => {
		pageState.init(id);
		return pageState.destroy;
	});
</script>

{#if pageState.source}
	<div class="props">
		<div class="line">
			<div class="icon">
				<TagIcon />
			</div>
			<div class="value">{locale.waterStatus(pageState.source.status)}</div>
		</div>
		<div class="line">
			<div class="icon">
				<Ruler />
			</div>
			<div class="value">
				{locale.distanceLabel(locale.meters(pageState.distance.toFixed(1)))}
			</div>
		</div>
	</div>

	{#if pageState.error}
		<p class="error">{pageState.error}</p>
	{/if}

	<Buttons>
		<Button onClick={() => pageState.handleConfirm(id)} disabled={pageState.busy} nowrap
			>{locale.confirm()}</Button
		>
		<Button type="secondary" onClick={() => pageState.handleCancel(id)} nowrap
			>{locale.editCancel()}</Button
		>
	</Buttons>
{/if}

<style>
	.props {
		opacity: 0.7;
		display: flex;
		flex-direction: column;
		gap: var(--space-xs);

		.line {
			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;

			display: flex;
			flex-direction: row;
			align-items: center;
			gap: var(--space-sm);

			.icon {
				width: 20px;
				height: 20px;
			}
		}
	}

	.error {
		color: var(--color-danger);
		margin: 0;
		font-size: var(--text-sm);
	}
</style>
