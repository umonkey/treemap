<script lang="ts">
	import { page } from '$app/state';
	import { locale as appLocale } from '$lib/locale';
	import { authStore, isAuthenticated } from '$lib/stores/authStore';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const host = $derived(page.url.host);

	$effect(() => {
		pageState.init(page.url.searchParams);
	});

	$effect(() => {
		if (pageState.redirect) {
			window.location.href = pageState.redirect;
		}
	});
</script>

<svelte:head>
	<title>{locale.title()} — {appLocale.appTitle()}</title>
</svelte:head>

<main class="oauth-page">
	<section class="oauth-card">
		<h1>{locale.heading()}</h1>

		{#if pageState.invalid}
			<p class="error">{pageState.error}</p>
		{:else if !$isAuthenticated}
			<p>{locale.signInPrompt(host)}</p>
			<div class="actions">
				<SignInButton />
			</div>
		{:else if pageState.params}
			<p>{locale.consentPrompt(host)}</p>

			{#if $authStore?.user?.name}
				<p class="muted">{locale.signedInAs($authStore.user.name)}</p>
			{/if}

			<dl class="details">
				<dt>{locale.clientLabel()}</dt>
				<dd class="mono">{pageState.params.clientId}</dd>

				<dt>{locale.redirectUriLabel()}</dt>
				<dd class="mono">{pageState.params.redirectUri}</dd>

				<dt>{locale.scopeLabel()}</dt>
				<dd class="mono">{pageState.params.scope}</dd>
			</dl>

			<p class="muted">{locale.permissionsNote()}</p>

			{#if pageState.error}
				<p class="error">{pageState.error}</p>
			{/if}

			<div class="actions">
				<Buttons>
					<Button type="button" disabled={pageState.submitting} onClick={pageState.approve}>
						{pageState.submitting ? locale.approvingButton() : locale.approveButton()}
					</Button>
					<Button type="secondary" disabled={pageState.submitting} onClick={pageState.deny}>
						{locale.denyButton()}
					</Button>
				</Buttons>
			</div>
		{/if}
	</section>
</main>

<style>
	.oauth-page {
		min-height: 100dvh;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: var(--space-md);
		box-sizing: border-box;
		background-color: var(--color-surface-2);
	}

	.oauth-card {
		width: 100%;
		max-width: 480px;
		padding: var(--space-lg);
		box-sizing: border-box;
		background-color: var(--color-surface-1);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		display: flex;
		flex-direction: column;
		gap: var(--space-md);
	}

	h1 {
		margin: 0;
		font-size: var(--text-lg);
	}

	p {
		margin: 0;
		line-height: 1.5;
	}

	.muted {
		font-size: var(--text-sm);
		color: var(--color-text-muted);
	}

	.error {
		font-size: var(--text-sm);
		color: var(--color-danger);
	}

	.details {
		margin: 0;
		padding: var(--space-sm);
		background-color: var(--color-surface-2);
		border-radius: var(--radius-sm);
		display: flex;
		flex-direction: column;
		gap: var(--space-xs);
		font-size: var(--text-sm);
	}

	dt {
		font-weight: 600;
		color: var(--color-text-muted);
	}

	dd {
		margin: 0 0 var(--space-xs);
		overflow-wrap: anywhere;
	}

	dd:last-child {
		margin-bottom: 0;
	}

	.mono {
		font-family: monospace;
	}

	.actions {
		display: flex;
		justify-content: flex-start;
	}
</style>
