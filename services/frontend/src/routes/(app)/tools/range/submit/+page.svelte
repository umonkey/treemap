<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import MapPreview from './MapPreview.svelte';
	import { RangeSubmitState } from './page.svelte.ts';
	import { lang } from './submitLang';

	const pageState = new RangeSubmitState();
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
				<MapPreview trees={pageState.trees} />
			</div>

			<div class="actions">
				<Button type="secondary" onClick={pageState.handleBack} disabled={pageState.submitting}
					>{lang.back}</Button
				>
				<Button type="button" onClick={pageState.handleSubmit} disabled={pageState.submitting}>
					{pageState.submitting ? lang.submitting : lang.submitTrees(pageState.trees.length)}
				</Button>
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

	.actions {
		display: flex;
		justify-content: space-between;
		align-items: center;
		gap: 8px;
		padding-top: 4px;
	}

	@media screen and (max-width: 767px) {
		.range-modal {
			padding: 12px 14px calc(16px + env(safe-area-inset-bottom));
		}

		.actions {
			flex-direction: column-reverse;
			align-items: stretch;
		}

		.actions :global(.button) {
			min-height: 44px;
			width: 100%;
		}
	}
</style>
