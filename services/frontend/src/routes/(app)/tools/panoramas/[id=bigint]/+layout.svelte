<script lang="ts">
	import { setContext, untrack } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import PanoramaHeader from '$lib/components/panoramas/PanoramaHeader.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { locale } from './lang';
	import { PANORAMA_CONTEXT_KEY, PanoramaLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new PanoramaLayoutState();
	setContext(PANORAMA_CONTEXT_KEY, state);

	const id = $derived(page.params.id as string);
	const pathname = $derived(page.url.pathname);
	const basePath = $derived(`/tools/panoramas/${id}`);

	$effect(() => {
		const cleanup = state.setup();
		untrack(() => state.reload(id));
		return cleanup;
	});

	$effect(() => {
		const status = state.panorama?.status;
		if (status && status !== 'SUCCESS' && status !== 'FAILURE') {
			state.startPolling(id);
		} else {
			state.stopPolling();
		}

		return () => {
			state.stopPolling();
		};
	});

	const tabs = $derived([
		{ title: locale.details(), link: basePath, active: pathname === basePath },
		{
			title: locale.comments(),
			link: `${basePath}/comments`,
			active: pathname === `${basePath}/comments`
		},
		{ title: locale.files(), link: `${basePath}/files`, active: pathname === `${basePath}/files` },
		{ title: locale.edit(), link: `${basePath}/edit`, active: pathname === `${basePath}/edit` },
		{
			title: locale.restart(),
			link: `${basePath}/restart`,
			active: pathname === `${basePath}/restart`
		}
	]);

	const titlePrefix = $derived.by(() => {
		if (pathname === `${basePath}/edit`) return 'Edit Panorama';
		if (pathname === `${basePath}/restart`) return 'Restart Panorama';
		return 'Panorama';
	});

	const title = $derived(state.panorama?.title || id);
</script>

<svelte:head>
	<title>{titlePrefix}: {title} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="panorama-title">Panoramas</h2>
{/snippet}

<MapPanel
	onClose={() => goto('/tools/panoramas')}
	modal
	modalWidth={960}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="pano:edit">
		<div class="panorama-modal">
			<div class="panorama-top">
				{#if state.panorama}
					<div class="panorama-summary">
						<PanoramaHeader
							{id}
							title={state.panorama.title}
							createdAt={state.panorama.created_at}
							status={state.panorama.status}
							bind:visible={state.panorama.visible}
						/>
					</div>
				{/if}

				<nav class="pano-tabs" aria-label="Panorama sections">
					{#each tabs as tab (tab.link)}
						<a
							class="pano-tab"
							class:is-active={tab.active}
							href={tab.link}
							aria-current={tab.active ? 'page' : undefined}>{tab.title}</a
						>
					{/each}
				</nav>
			</div>

			<div class="panorama-body">
				{#if state.error}
					<p class="error" role="alert">Error loading panorama: {state.error.description}</p>
				{/if}

				{@render children()}
			</div>
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.panorama-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.panorama-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.panorama-top {
		flex: 0 0 auto;
	}

	.panorama-summary {
		padding: 12px 16px 0;
	}

	.pano-tabs {
		display: flex;
		gap: 4px;
		padding: 0 6px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-solid);
		overflow-x: auto;
	}

	.pano-tab {
		position: relative;
		display: inline-flex;
		align-items: center;
		height: 38px;
		padding: 0 12px;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		transition: color var(--duration-fast) var(--ease-standard);
	}

	.pano-tab:hover {
		color: var(--text-primary);
	}

	.pano-tab.is-active {
		color: var(--accent-text);
	}

	.pano-tab.is-active::after {
		content: '';
		position: absolute;
		left: 10px;
		right: 10px;
		bottom: 0;
		height: 2px;
		background: var(--accent);
		border-radius: 2px 2px 0 0;
	}

	.panorama-body {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 14px;
	}

	.panorama-body :global(article) {
		margin-top: 0;
	}

	.error {
		color: var(--color-danger);
		font-size: var(--text-xs);
		margin: 0;
	}

	@media screen and (max-width: 767px) {
		.panorama-summary {
			padding: 12px 14px 0;
		}

		.panorama-body {
			padding: 14px 14px calc(16px + env(safe-area-inset-bottom));
		}
	}
</style>
