<script lang="ts">
	import { createPanorama } from '$lib/api/panoramas';
	import { goto } from '$app/navigation';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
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
				<button class="pano-btn primary" type="submit" disabled={isBusy || !title}>
					Create Panorama
				</button>
				<a class="pano-btn" href="/tools/panoramas">Cancel</a>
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

	.pano-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 36px;
		padding: 0 14px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.pano-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.pano-btn.primary {
		border-color: transparent;
		background: var(--accent);
		color: var(--text-inverse);
	}

	.pano-btn.primary:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.pano-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.pano-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}
</style>
