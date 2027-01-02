<script lang="ts">
	import { createPanorama } from '$lib/api/panoramas';
	import { goto } from '$app/navigation';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
	import Form from '$lib/ui/form/Form.svelte';

	let title = $state('');
	let isBusy = $state(false);
	let error = $state('');

	async function handleSubmit() {
		if (!title || isBusy) return;
		isBusy = true;
		error = '';

		const res = await createPanorama({ title });
		if (res.status >= 200 && res.status < 300 && res.data) {
			goto(`/tools/panoramas/${res.data.id}`);
		} else {
			error = res.error?.description || 'Failed to create panorama';
			isBusy = false;
		}
	}
</script>

<svelte:head>
	<title>Add Panorama — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="modal-title">Add Panorama</h2>
{/snippet}

<MapPanel
	onClose={() => goto('/tools/panoramas')}
	modal
	modalWidth={520}
	modalHeight={360}
	dividedHeader
	{header}
>
	<AuthWrapper permission="pano:edit">
		<Form onSubmit={handleSubmit}>
			<TextInput
				label="Title"
				value={title}
				onChange={(v) => (title = v)}
				placeholder="Enter panorama title"
			/>

			{#if error}
				<p class="error">{error}</p>
			{/if}

			<div class="actions">
				<Button type="submit" disabled={isBusy || !title}>Create Panorama</Button>
				<Button type="secondary" link="/tools/panoramas">Cancel</Button>
			</div>
		</Form>
	</AuthWrapper>
</MapPanel>

<style>
	.modal-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.error {
		color: var(--color-danger);
		font-size: var(--text-xs);
		margin: 0;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
	}
</style>
