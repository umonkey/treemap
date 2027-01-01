<script lang="ts">
	import { locale as appLocale } from '$lib/locale';
	import CheckIcon from '$lib/icons/CheckIcon.svelte';
	import CopyIcon from '$lib/icons/CopyIcon.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import Form from '$lib/ui/form/Form.svelte';
	import PageHeader from '$lib/ui/header/PageHeader.svelte';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import TextInput from '$lib/ui/text-input/TextInput.svelte';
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

<article>
	<PageHeader text={locale.heading()} />

	{#if !authStore.isAuthenticated}
		<p>{locale.signInPrompt()}</p>
		<div class="sign-in">
			<SignInButton />
		</div>
	{:else}
		<p>{locale.intro()}</p>

		<section class="create-section">
			<Form onSubmit={pageState.create}>
				<TextInput
					label={locale.nameLabel()}
					placeholder={locale.namePlaceholder()}
					value={pageState.name}
					onChange={(value) => (pageState.name = value)}
					disabled={pageState.creating}
				/>

				<Buttons>
					<Button type="submit" disabled={pageState.creating || !pageState.name.trim()}>
						{pageState.creating ? locale.creating() : locale.create()}
					</Button>
				</Buttons>
			</Form>

			{#if pageState.createdUrl}
				<div class="reveal">
					<h3>{locale.createdHeading()}</h3>
					<p class="warning">{locale.createdWarning()}</p>

					<div class="url">
						<input
							type="text"
							readonly
							value={pageState.createdUrl}
							aria-label={locale.endpointLabel()}
						/>
						<button
							type="button"
							class="copy"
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

					<Buttons>
						<Button type="outline" onClick={pageState.dismissCreated}>
							{locale.dismiss()}
						</Button>
					</Buttons>
				</div>
			{/if}
		</section>

		{#if pageState.error}
			<p class="error">{pageState.error.description}</p>
		{/if}

		{#if pageState.tokens.length > 0}
			<section class="tokens-section">
				<h2>{locale.tokensHeading()}</h2>

				<div class="token-list">
					<table>
						<thead>
							<tr>
								<th>{locale.nameColumn()}</th>
								<th>{locale.hintColumn()}</th>
								<th>{locale.createdColumn()}</th>
								<th>{locale.lastUsedColumn()}</th>
								<th>{locale.requestCountColumn()}</th>
								<th>{locale.statusColumn()}</th>
								<th></th>
							</tr>
						</thead>
						<tbody>
							{#each pageState.tokens as token (token.id)}
								<tr>
									<td>{token.name}</td>
									<td class="mono">{token.hint}</td>
									<td>{formatDate(token.created_at)}</td>
									<td>
										{token.last_used_at ? formatDateTime(token.last_used_at) : locale.never()}
									</td>
									<td>{token.request_count}</td>
									<td class:expired={token.expired}>
										{token.expired ? locale.expired() : locale.active()}
									</td>
									<td class="actions">
										<Button
											type="button"
											disabled={pageState.deletingId === token.id}
											onClick={() => pageState.remove(token.id)}
										>
											{pageState.deletingId === token.id ? locale.deleting() : locale.delete()}
										</Button>
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
		{/if}
	{/if}
</article>

<style>
	p {
		line-height: 1.5;
	}

	.sign-in {
		display: flex;
		justify-content: flex-start;
	}

	.create-section {
		margin-bottom: var(--space-lg);
		padding-bottom: var(--space-md);
		border-bottom: 1px solid var(--color-sep);
	}

	.reveal {
		margin-top: var(--space-md);
		padding: var(--space-md);
		background-color: var(--color-surface-2);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
	}

	.reveal h3 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 400;
	}

	.warning {
		margin: 0;
		color: var(--color-danger);
	}

	.url {
		display: flex;
		align-items: stretch;
		gap: var(--space-sm);
	}

	.url input {
		flex: 1;
		min-width: 0;
		padding: var(--space-sm);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		background-color: var(--input-bg);
		color: var(--color-text);
		font-family: monospace;
		line-height: 1.25em;
		outline: none;
	}

	.url input:focus,
	.url input:focus-visible {
		border-color: var(--color-border-focus);
	}

	.copy {
		flex: 0 0 auto;
		width: 2.125rem;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: 0;
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		background-color: transparent;
		color: var(--color-text);
		cursor: pointer;
	}

	.copy:hover {
		background-color: var(--color-surface-2);
	}

	.copy:focus-visible {
		outline: 2px solid var(--color-border-focus);
		outline-offset: 2px;
	}

	.copy :global(svg) {
		width: 1.125rem;
		height: 1.125rem;
	}

	.token-list {
		overflow-x: auto;
	}

	.token-list table {
		width: 100%;
		border-collapse: collapse;
	}

	.token-list th,
	.token-list td {
		padding: var(--space-sm);
		border: 1px solid var(--color-border);
		text-align: left;
		white-space: nowrap;
	}

	.mono {
		font-family: monospace;
	}

	.expired {
		color: var(--color-danger);
	}

	.actions {
		text-align: right;
	}

	.error {
		color: var(--color-danger);
	}
</style>
