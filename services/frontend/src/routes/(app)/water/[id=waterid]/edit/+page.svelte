<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import DropdownInput from '$lib/ui/dropdown-input/DropdownInput.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import FormElement from '$lib/ui/form-element/FormElement.svelte';
	import { WATER_CONTEXT_KEY, type WaterLayoutState } from '../layout.svelte.ts';
	import { PageState } from './page.svelte';

	const layoutState = getContext<WaterLayoutState>(WATER_CONTEXT_KEY);

	const pageState = new PageState();

	const id = $derived(page.params.id as string);
	const canManage = $derived(authStore.hasPermission('water:manage'));

	const statuses = $derived([
		{ id: 'operational', label: locale.waterStatus('operational') },
		{ id: 'dead', label: locale.waterStatus('dead') },
		{ id: 'gone', label: locale.waterStatus('gone') }
	]);

	$effect(() => {
		if (!canManage) {
			goto(routes.waterDetails(id));
		}
	});

	$effect(() => {
		if (layoutState.source) {
			pageState.init(layoutState.source);
		}
	});
</script>

{#if canManage && layoutState.source}
	<Form onSubmit={() => pageState.handleConfirm(id, layoutState.applyUpdate)}>
		<FormElement label={locale.statusLabel()}>
			<DropdownInput
				value={pageState.status}
				options={statuses}
				ariaLabel={locale.statusLabel()}
				onChange={pageState.handleStatusChange}
			/>
		</FormElement>

		{#if pageState.error}
			<p class="error">{pageState.error}</p>
		{/if}

		<Buttons>
			<Button disabled={pageState.saving} nowrap>{locale.editSave()}</Button>
			<Button
				type="secondary"
				onClick={() => pageState.handleCancel(id)}
				disabled={pageState.saving}
				nowrap>{locale.editCancel()}</Button
			>
		</Buttons>
	</Form>
{/if}

<style>
	.error {
		color: var(--color-danger);
		margin: 0;
		font-size: var(--text-sm);
	}
</style>
