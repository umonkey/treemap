<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import LocationInput from '$lib/ui/location-input/LocationInput.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import MapPreview from './MapPreview.svelte';
	import { RangeSetupState } from './page.svelte.ts';
	import { lang } from './setupLang';

	const pageState = new RangeSetupState();
</script>

<svelte:head>
	<title>{lang.title} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="range-title">{lang.title}</h2>
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={760}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="tree:create">
		<div class="range-modal">
			<p class="range-intro">{lang.intro}</p>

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

			<div class="actions">
				<button
					type="button"
					class="range-btn primary"
					disabled={!pageState.canContinue}
					onclick={pageState.handleContinue}>Continue</button
				>
			</div>
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.range-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.range-modal {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.range-intro {
		margin: 0;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.preview-container {
		width: 100%;
	}

	.gcp-list {
		display: flex;
		flex-direction: column;
		gap: 10px;
	}

	.range-modal :global(.form-element) {
		gap: 5px;
	}

	.range-modal :global(.form-element > label > span) {
		margin-bottom: 0;
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
	}

	.range-modal :global(input) {
		box-sizing: border-box;
		height: 36px;
		padding: 0 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-sm);
		outline: none;
	}

	.range-modal :global(input:focus) {
		border-color: var(--accent);
	}

	.range-modal :global(.form-element .group .button) {
		height: 36px;
		width: 36px;
		min-width: 36px;
		padding: 0;
		border-radius: var(--radius-control);
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.range-modal :global(.form-element .group .button svg) {
		width: 16px;
		height: 16px;
		display: block;
		flex: 0 0 auto;
	}

	.actions {
		display: flex;
		justify-content: flex-end;
		gap: 8px;
		padding-top: 4px;
	}

	.range-btn {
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
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.range-btn:hover:not(:disabled) {
		background: var(--surface-hover);
	}

	.range-btn.primary {
		border-color: transparent;
		background: var(--accent);
		color: var(--text-inverse);
	}

	.range-btn.primary:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.range-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.range-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media screen and (max-width: 767px) {
		.range-modal {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}

		.range-modal :global(input),
		.range-modal :global(.form-element .group .button) {
			height: 44px;
		}

		.range-modal :global(.form-element .group .button) {
			width: 44px;
			min-width: 44px;
		}

		.range-btn {
			min-height: 44px;
			width: 100%;
		}

		.actions {
			display: grid;
			grid-template-columns: 1fr;
		}
	}
</style>
