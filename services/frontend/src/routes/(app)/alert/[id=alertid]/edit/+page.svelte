<script lang="ts">
	import { getContext } from 'svelte';
	import { page } from '$app/state';
	import { locale as appLocale } from '$lib/locale';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import { ALERT_CONTEXT_KEY, type AlertLayoutState } from '../layout.svelte.ts';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const layoutState = getContext<AlertLayoutState>(ALERT_CONTEXT_KEY);

	const pageState = new PageState();

	const id = $derived(page.params.id as string);

	$effect(() => {
		if (layoutState.alert) {
			pageState.init(layoutState.alert);
		}
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#if layoutState.alert}
	<Form onSubmit={() => pageState.handleSave(id, layoutState.applyUpdate)}>
		{#if pageState.error}
			<div class="error" role="alert">{pageState.error}</div>
		{/if}

		<TextInput
			ariaLabel={locale.descriptionAriaLabel()}
			placeholder={locale.descriptionPlaceholder()}
			value={pageState.description}
			multiline
			onChange={(value) => (pageState.description = value)}
		/>

		<Buttons>
			<Button disabled={!pageState.canSave} nowrap>
				{pageState.saving ? locale.savingButton() : locale.saveButton()}
			</Button>
			<Button
				type="secondary"
				onClick={() => pageState.handleCancel(id)}
				disabled={pageState.saving}
				nowrap
			>
				{appLocale.editCancel()}
			</Button>
		</Buttons>
	</Form>
{/if}

<style>
	.error {
		color: var(--color-danger-fg);
		background-color: var(--color-danger);
		border-radius: var(--radius-sm);
		padding: var(--space-sm);
	}
</style>
