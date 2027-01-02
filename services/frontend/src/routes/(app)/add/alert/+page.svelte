<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import { PageState } from './page.svelte';
	import { locale } from './lang';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import PhotoPicker from './PhotoPicker.svelte';
	import PhotoQueue from './PhotoQueue.svelte';
	import { mapMode } from '$lib/stores/mapMode.svelte';
	import CloseOnEscape from '$lib/components/layout/CloseOnEscape.svelte';
	import { onMount } from 'svelte';
	import '$lib/styles/variables.css';

	const pageState = new PageState();

	onMount(() => {
		mapMode.set('add');
		return () => {
			mapMode.set(undefined);
			pageState.destroy();
		};
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

<CloseOnEscape onClose={pageState.handleCancel} />

<MapPanel onClose={pageState.handleCancel} dividedHeader title={locale.title()}>
	<div class="alert-page">
		<Form onSubmit={pageState.handleSend}>
			<TextInput
				label={locale.descriptionAriaLabel()}
				placeholder={locale.descriptionPlaceholder()}
				value={pageState.description}
				multiline
				onChange={(value) => (pageState.description = value)}
			/>

			<PhotoQueue
				items={pageState.photos.map((photo) => ({ url: photo.url }))}
				onRemove={pageState.removePhoto}
			/>

			<div class="actions">
				<PhotoPicker onFiles={pageState.addFiles} disabled={pageState.saving} />

				<Button type="submit" disabled={!pageState.canSend} nowrap>
					{pageState.saving ? locale.sendingButton() : locale.sendButton()}
				</Button>
			</div>
		</Form>
	</div>
</MapPanel>

<style>
	.alert-page {
		display: flex;
		flex-direction: column;
		min-height: 0;
	}

	.alert-page :global(form) {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.alert-page :global(.form-element) {
		gap: 5px;
	}

	.alert-page :global(.form-element > label > span) {
		display: block;
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.alert-page :global(.form-element .hint) {
		display: none;
	}

	.alert-page :global(.form-element textarea) {
		box-sizing: border-box;
		width: 100%;
		min-height: 96px;
		padding: 8px 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.4;
		outline: none;
		resize: vertical;
	}

	.alert-page :global(.form-element textarea:focus) {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.actions {
		display: flex;
		flex-direction: row;
		align-items: center;
		gap: var(--space-sm);
	}

	.actions :global(.button) {
		margin-left: auto;
	}

	@media screen and (max-width: 767px) {
		.alert-page :global(.form-element textarea) {
			min-height: 88px;
		}

		.actions :global(.button) {
			flex: 1 1 auto;
			min-height: 44px;
		}
	}
</style>
