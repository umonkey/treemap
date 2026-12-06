<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { locale } from '$lib/locale';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const id = $derived(page.params.id as string);

	onMount(() => {
		pageState.init(id);
		return pageState.destroy;
	});
</script>

{#if pageState.tree}
	<p>{locale.moveHint()}</p>

	<p>{locale.distanceLabel(locale.meters(pageState.distance.toFixed(1)))}</p>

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
	.error {
		color: var(--color-danger);
		margin: 0;
		font-size: var(--text-sm);
	}
</style>
