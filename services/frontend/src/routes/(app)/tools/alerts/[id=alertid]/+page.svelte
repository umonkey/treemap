<script lang="ts">
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import Gallery from '$lib/components/photos/Gallery.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { formatDateTime, shortenDisplayName } from '$lib/utils/strings';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const id = $derived(page.params.id as string);
	const alert = $derived(pageState.alert);
	const reporter = $derived(alert ? pageState.reporter(alert) : undefined);

	$effect(() => {
		const cleanup = pageState.setup();
		return cleanup;
	});

	$effect(() => {
		if (id) {
			untrack(() => pageState.reload(id));
		}
	});
</script>

<svelte:head>
	<title>{locale.tabTitle(id)} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="alert-title">{locale.heading(id)}</h2>
{/snippet}

{#snippet actions()}
	{#if alert}
		<a class="alert-edit" href={routes.alertEdit(alert.id)}>{locale.edit()}</a>
	{/if}
{/snippet}

<MapPanel
	onClose={() => goto(routes.toolsAlerts())}
	modal
	modalWidth={720}
	modalHeight={680}
	dividedHeader
	nopadding
	noScroll
	{header}
	{actions}
>
	<AuthWrapper permission="alert:manage">
		<div class="alert-detail">
			{#if pageState.isLoading}
				<div class="alert-state" aria-busy="true">{locale.loading()}</div>
			{:else if pageState.error}
				<div class="alert-state error" role="alert">
					{locale.error(pageState.error.description)}
				</div>
			{:else if alert}
				<div class="alert-detail-body">
					<dl class="details">
						<dt>{locale.source()}</dt>
						<dd>{alert.source === 'telegram' ? locale.telegram() : locale.web()}</dd>

						<dt>{locale.reporter()}</dt>
						<dd>
							{#if reporter}
								<a href={`/tools/users/${reporter.id}`}>{shortenDisplayName(reporter.name)}</a>
							{:else if alert.source === 'telegram' && alert.username}
								<a href={`https://t.me/${alert.username}`} target="_blank" rel="noreferrer"
									>@{alert.username}</a
								>
							{:else}
								{locale.unknownReporter()}
							{/if}
						</dd>

						<dt>{locale.status()}</dt>
						<dd>{alert.status}</dd>

						<dt>{locale.createdAt()}</dt>
						<dd>{formatDateTime(alert.created_at)}</dd>

						{#if alert.responded_at !== null}
							<dt>{locale.respondedAt()}</dt>
							<dd>{formatDateTime(alert.responded_at)}</dd>
						{/if}

						<dt>{locale.coordinates()}</dt>
						<dd>
							{#if alert.lat !== null && alert.lon !== null}
								<span>{alert.lat.toFixed(6)}, {alert.lon.toFixed(6)}</span>
								<span class="coord-links">
									<a
										href={`https://www.openstreetmap.org/?mlat=${alert.lat}&mlon=${alert.lon}#map=19/${alert.lat}/${alert.lon}`}
										target="_blank"
										rel="noreferrer">{locale.osm()}</a
									>
									<a
										href={`https://www.google.com/maps?q=${alert.lat},${alert.lon}&t=h&z=19`}
										target="_blank"
										rel="noreferrer">{locale.google()}</a
									>
								</span>
							{:else}
								{locale.emptyValue()}
							{/if}
						</dd>

						{#if alert.response_text !== null}
							<dt>{locale.response()}</dt>
							<dd class="pre-wrap">{alert.response_text}</dd>
						{/if}
					</dl>

					<section>
						<h3>{locale.description()}</h3>
						<p class="pre-wrap">{alert.description || locale.emptyValue()}</p>
					</section>

					<section>
						<h3>{locale.photos()}</h3>
						<Gallery
							id={alert.id}
							targetType="alert"
							canUpload={authStore.hasPermission('photo:create')}
						/>
					</section>

					<div class="actions">
						<a class="alert-btn" href={routes.toolsAlerts()}>{locale.backToAlerts()}</a>
					</div>
				</div>
			{/if}
		</div>
	</AuthWrapper>
</MapPanel>

<style>
	.alert-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.alert-edit {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 30px;
		padding: 0 12px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.alert-edit:hover {
		background: var(--surface-hover);
	}

	.alert-edit:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.alert-detail {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.alert-detail-body {
		flex: 1 1 auto;
		min-height: 0;
		overflow-y: auto;
		padding: 16px;
		display: flex;
		flex-direction: column;
		gap: 16px;
	}

	.alert-state {
		padding: 28px 16px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.alert-state.error {
		color: var(--color-danger);
	}

	.details {
		margin: 0;
		display: grid;
		grid-template-columns: max-content minmax(0, 1fr);
		gap: 10px 18px;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.details dt {
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		padding-top: 1px;
	}

	.details dd {
		margin: 0;
		color: var(--text-primary);
		overflow-wrap: anywhere;
	}

	.details a {
		color: var(--accent-text);
		font-weight: 600;
		text-decoration: none;
	}

	.details a:hover {
		text-decoration: underline;
	}

	.pre-wrap {
		white-space: pre-wrap;
	}

	.coord-links {
		display: inline-flex;
		gap: 10px;
		margin-left: 10px;
	}

	section {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}

	section h3 {
		margin: 0;
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
	}

	section p {
		margin: 0;
		color: var(--text-primary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 8px;
		padding-top: 4px;
	}

	.alert-btn {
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
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.alert-btn:hover {
		background: var(--surface-hover);
	}

	.alert-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	@media screen and (max-width: 767px) {
		.alert-detail-body {
			padding: 14px 14px calc(16px + env(safe-area-inset-bottom));
		}

		.details {
			grid-template-columns: 1fr;
			gap: 3px;
		}

		.details dd {
			margin-bottom: 10px;
		}

		.alert-btn {
			min-height: 44px;
			width: 100%;
		}

		.actions {
			display: grid;
			grid-template-columns: 1fr;
		}
	}
</style>
