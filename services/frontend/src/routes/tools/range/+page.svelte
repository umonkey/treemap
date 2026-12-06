<script lang="ts">
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import LocationInput from '$lib/ui/location-input/LocationInput.svelte';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import MapPreview from './MapPreview.svelte';
	import { RangeSetupState } from './page.svelte.ts';
	import { lang } from './setupLang';

	const pageState = new RangeSetupState();
</script>

<svelte:head>
	<title>{lang.title}</title>
</svelte:head>

<AuthWrapper permission="tree:create">
	<div class="range-setup">
		<h1>{lang.title}</h1>
		<p class="intro">{lang.intro}</p>

		<div class="preview-container">
			<MapPreview gcps={pageState.gcpsWithLabels} />
		</div>

		<div class="gcp-list">
			{#each pageState.gcps as gcp, i}
				{#if i === 0 || (pageState.gcps[i - 1] !== null && !Number.isNaN(pageState.gcps[i - 1]?.lat) && !Number.isNaN(pageState.gcps[i - 1]?.lng) && !(pageState.gcps[i - 1]?.lat === 0 && pageState.gcps[i - 1]?.lng === 0))}
					{@const label = String.fromCharCode(65 + i)}
					<LocationInput
						label={lang.gcpLabel(label)}
						value={gcp}
						onChange={(val) => pageState.setGcp(i, val)}
						onClear={() => pageState.clearGcp(i)}
					/>
				{/if}
			{/each}
		</div>

		<Buttons>
			<Button disabled={!pageState.canContinue} onClick={pageState.handleContinue}>Continue</Button>
		</Buttons>
	</div>
</AuthWrapper>

<style>
	.range-setup {
		display: flex;
		flex-direction: column;
		gap: var(--space-lg);
		background: var(--color-surface-2);
		color: var(--color-text);
	}

	h1 {
		margin: 0;
		font-size: var(--text-xl);
		font-weight: 500;
	}

	.intro {
		margin: 0;
		color: var(--color-text-muted);
		font-size: var(--text-sm);
		line-height: 1.4;
	}

	.preview-container {
		width: 100%;
	}

	.gcp-list {
		display: flex;
		flex-direction: column;
		gap: var(--space-md);
	}
</style>
