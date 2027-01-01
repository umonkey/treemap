<script lang="ts">
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import CheckIcon from '$lib/icons/CheckIcon.svelte';
	import CopyIcon from '$lib/icons/CopyIcon.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import { formatDate, formatDateTime } from '$lib/utils/strings';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	$effect(() => {
		pageState.reload();
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="mcp-title">{locale.heading()}</h2>
	{#if authStore.isAuthenticated && !pageState.loading && !pageState.error}
		<span class="mcp-count">{pageState.tokens.length}</span>
	{/if}
{/snippet}

<MapPanel
	onClose={() => goto(routes.home())}
	modal
	modalWidth={authStore.isAuthenticated ? 920 : 460}
	modalHeight={authStore.isAuthenticated ? 680 : undefined}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<div class="mcp-modal">
		{#if !authStore.isAuthenticated}
			<div class="mcp-signin">
				<p>{locale.signInPrompt()}</p>
				<SignInButton />
			</div>
		{:else}
			<div class="mcp-intro">
				<p>{locale.intro()}</p>
			</div>

			<Form onSubmit={pageState.create}>
				<div class="mcp-toolbar">
					<input
						class="mcp-search"
						type="text"
						placeholder={locale.namePlaceholder()}
						aria-label={locale.nameLabel()}
						autocomplete="off"
						bind:value={pageState.name}
						disabled={pageState.creating}
					/>
					<button
						class="mcp-create"
						type="submit"
						disabled={pageState.creating || !pageState.name.trim()}
					>
						{pageState.creating ? locale.creating() : locale.create()}
					</button>
				</div>
			</Form>

			{#if pageState.error}
				<p class="mcp-error" role="alert">{pageState.error.description}</p>
			{/if}

			{#if pageState.createdUrl}
				<div class="mcp-reveal">
					<h3>{locale.createdHeading()}</h3>
					<p class="warning">{locale.createdWarning()}</p>

					<div class="mcp-url">
						<input
							type="text"
							readonly
							value={pageState.createdUrl}
							aria-label={locale.endpointLabel()}
						/>
						<button
							type="button"
							class="mcp-copy"
							onclick={pageState.copy}
							aria-label={pageState.copied ? locale.copied() : locale.copy()}
							title={pageState.copied ? locale.copied() : locale.copy()}
						>
							{#if pageState.copied}
								<CheckIcon />
							{:else}
								<CopyIcon />
							{/if}
						</button>
					</div>

					<div class="mcp-reveal-actions">
						<button type="button" class="mcp-btn" onclick={pageState.dismissCreated}>
							{locale.dismiss()}
						</button>
					</div>
				</div>
			{/if}

			{#if pageState.tokens.length > 0}
				<div class="mcp-table-wrap">
					<table class="mcp-table">
						<thead>
							<tr>
								<th class="data-col-name">{locale.nameColumn()}</th>
								<th class="data-col-hint">{locale.hintColumn()}</th>
								<th class="data-col-date data-col-created">{locale.createdColumn()}</th>
								<th class="data-col-date data-col-last-used">{locale.lastUsedColumn()}</th>
								<th class="col-num data-col-num data-col-requests">
									{locale.requestCountColumn()}
								</th>
								<th class="data-col-status">{locale.statusColumn()}</th>
								<th class="data-col-actions"></th>
							</tr>
						</thead>
						<tbody>
							{#each pageState.tokens as token (token.id)}
								<tr>
									<td class="col-name data-col-name">{token.name}</td>
									<td class="mono data-col-hint">{token.hint}</td>
									<td class="col-date data-col-created">{formatDate(token.created_at)}</td>
									<td class="col-date data-col-last-used">
										{token.last_used_at ? formatDateTime(token.last_used_at) : locale.never()}
									</td>
									<td class="col-num data-col-num data-col-requests">{token.request_count}</td>
									<td class="data-col-status">
										<span class="mcp-status" class:expired={token.expired}>
											{token.expired ? locale.expired() : locale.active()}
										</span>
									</td>
									<td class="actions data-col-actions">
										<button
											type="button"
											class="mcp-delete"
											disabled={pageState.deletingId === token.id}
											onclick={() => pageState.remove(token.id)}
										>
											{pageState.deletingId === token.id ? locale.deleting() : locale.delete()}
										</button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			{/if}
		{/if}
	</div>
</MapPanel>

<style>
	.mcp-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.mcp-count {
		display: inline-flex;
		align-items: center;
		padding: 1px 7px;
		border-radius: var(--radius-full);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: 11px;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}

	.mcp-modal {
		display: flex;
		flex-direction: column;
		flex: 1 1 auto;
		min-height: 0;
	}

	.mcp-modal :global(form) {
		flex: 0 0 auto;
	}

	.mcp-signin {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 12px;
		padding: 16px;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.mcp-signin p {
		margin: 0;
	}

	.mcp-intro {
		flex: 0 0 auto;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
		color: var(--text-secondary);
		font-size: var(--text-xs);
		line-height: 1.5;
	}

	.mcp-intro p {
		margin: 0;
	}

	.mcp-toolbar {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-muted);
	}

	.mcp-search {
		flex: 1 1 auto;
		min-width: 0;
		height: 34px;
		padding: 0 10px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-xs);
		outline: none;
	}

	.mcp-search:focus {
		border-color: var(--accent);
		box-shadow: 0 0 0 2px var(--accent-soft);
	}

	.mcp-search::placeholder {
		color: var(--text-muted);
	}

	.mcp-search:disabled {
		opacity: 0.6;
	}

	.mcp-create {
		flex: 0 0 auto;
		height: 34px;
		padding: 0 12px;
		border: 0;
		border-radius: var(--radius-control);
		background: var(--accent);
		color: var(--text-inverse);
		font-family: inherit;
		font-size: var(--text-xs);
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
		transition: background var(--duration-fast) var(--ease-standard);
	}

	.mcp-create:hover:not(:disabled) {
		background: var(--accent-hover);
	}

	.mcp-create:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.mcp-error {
		flex: 0 0 auto;
		margin: 0;
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		background: var(--status-hazard-soft);
		color: var(--status-hazard);
		font-size: var(--text-xs);
		line-height: 1.4;
	}

	.mcp-reveal {
		flex: 0 0 auto;
		display: flex;
		flex-direction: column;
		gap: 8px;
		margin: 12px 16px 0;
		padding: 12px;
		border: 1px solid var(--border);
		border-radius: var(--radius-control);
		background: var(--surface-muted);
	}

	.mcp-reveal h3 {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 700;
		color: var(--text-primary);
	}

	.mcp-reveal .warning {
		margin: 0;
		color: var(--status-hazard);
		font-size: var(--text-xs);
		line-height: 1.4;
	}

	.mcp-url {
		display: flex;
		align-items: stretch;
		gap: 8px;
	}

	.mcp-url input {
		flex: 1 1 auto;
		min-width: 0;
		height: 36px;
		padding: 0 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: var(--font-mono);
		font-size: var(--text-xs);
		outline: none;
	}

	.mcp-url input:focus {
		border-color: var(--accent);
	}

	.mcp-copy {
		flex: 0 0 36px;
		width: 36px;
		height: 36px;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		cursor: pointer;
	}

	.mcp-copy:hover {
		background: var(--surface-hover);
	}

	.mcp-copy :global(svg) {
		width: 16px;
		height: 16px;
	}

	.mcp-reveal-actions {
		display: flex;
		justify-content: flex-end;
	}

	.mcp-btn {
		height: 32px;
		padding: 0 12px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-xs);
		font-weight: 600;
		white-space: nowrap;
		cursor: pointer;
	}

	.mcp-btn:hover {
		background: var(--surface-hover);
	}

	.mcp-search:focus-visible,
	.mcp-create:focus-visible,
	.mcp-copy:focus-visible,
	.mcp-btn:focus-visible,
	.mcp-delete:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.mcp-table-wrap {
		flex: 1 1 auto;
		min-height: 0;
		margin-top: 12px;
		overflow-y: auto;
		overflow-x: auto;
	}

	.mcp-table {
		width: 100%;
		min-width: 780px;
		border-collapse: collapse;
		font-size: var(--text-xs);
		line-height: 1.45;
	}

	.mcp-table thead th {
		position: sticky;
		top: 0;
		z-index: 1;
		background: var(--surface-solid);
		color: var(--text-muted);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.04em;
		text-align: left;
		padding: 9px 16px;
		border-bottom: 1px solid var(--border-strong);
		white-space: nowrap;
	}

	.mcp-table tbody td {
		padding: 10px 16px;
		border-bottom: 1px solid var(--border);
		vertical-align: middle;
		color: var(--text-primary);
	}

	.mcp-table tbody tr:hover {
		background: var(--surface-hover);
	}

	.mcp-table tbody tr:last-child td {
		border-bottom: 0;
	}

	.mcp-table thead th.col-num,
	.mcp-table td.col-num {
		text-align: right;
		white-space: nowrap;
		font-variant-numeric: tabular-nums;
	}

	.mcp-table td.col-num {
		color: var(--text-secondary);
	}

	.col-name {
		font-weight: 600;
	}

	.mono {
		font-family: var(--font-mono);
		color: var(--text-secondary);
	}

	.col-date {
		white-space: nowrap;
		color: var(--text-secondary);
		font-variant-numeric: tabular-nums;
	}

	.mcp-status {
		display: inline-flex;
		align-items: center;
		padding: 2px 8px;
		border-radius: var(--radius-full);
		background: var(--status-healthy-soft);
		color: var(--status-healthy);
		font-size: 11px;
		font-weight: 700;
		white-space: nowrap;
	}

	.mcp-status.expired {
		background: var(--status-hazard-soft);
		color: var(--status-hazard);
	}

	.mcp-table td.actions {
		text-align: right;
		white-space: nowrap;
	}

	.mcp-delete {
		height: 28px;
		padding: 0 10px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-secondary);
		font-family: inherit;
		font-size: 11px;
		font-weight: 600;
		cursor: pointer;
	}

	.mcp-delete:hover:not(:disabled) {
		background: var(--status-hazard-soft);
		border-color: var(--status-hazard);
		color: var(--status-hazard);
	}

	.mcp-delete:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	@media screen and (max-width: 767px) {
		.mcp-intro,
		.mcp-toolbar,
		.mcp-error {
			padding-left: 14px;
			padding-right: 14px;
		}

		.mcp-reveal {
			margin-left: 14px;
			margin-right: 14px;
		}

		.mcp-table {
			min-width: 0;
			display: block;
		}

		.mcp-table thead {
			display: none;
		}

		.mcp-table tbody {
			display: block;
		}

		.mcp-table tbody tr {
			display: flex;
			flex-wrap: wrap;
			align-items: center;
			gap: 4px 8px;
			padding: 11px 14px;
			border-bottom: 1px solid var(--border);
		}

		.mcp-table tbody tr:last-child {
			border-bottom: 0;
		}

		.mcp-table tbody tr::after {
			content: '';
			order: 4;
			flex-basis: 100%;
			height: 0;
		}

		.mcp-table tbody td {
			padding: 0;
			border-bottom: 0;
			width: auto;
			text-align: left;
		}

		.mcp-table .data-col-name {
			order: 1;
			flex: 1 1 0;
			min-width: 0;
			font-size: var(--text-sm);
			line-height: 1.3;
		}

		.mcp-table .data-col-status {
			order: 2;
			flex: 0 0 auto;
		}

		.mcp-table .data-col-actions {
			order: 3;
			flex: 0 0 auto;
			text-align: right;
		}

		.mcp-table .data-col-hint {
			order: 5;
			flex-basis: 100%;
			font-size: 11px;
			color: var(--text-muted);
		}

		.mcp-table .data-col-created {
			order: 6;
		}

		.mcp-table .data-col-last-used {
			order: 7;
		}

		.mcp-table .data-col-requests {
			order: 8;
		}

		.mcp-table .data-col-created,
		.mcp-table .data-col-last-used,
		.mcp-table .data-col-requests {
			width: auto;
			font-size: 11px;
			color: var(--text-muted);
			white-space: nowrap;
		}

		.mcp-table .data-col-last-used::before,
		.mcp-table .data-col-requests::before {
			content: '·';
			margin-right: 8px;
			opacity: 0.6;
		}
	}
</style>
