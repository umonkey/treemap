<script lang="ts">
	import { page } from '$app/state';
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import { locale } from './lang';
	import { PageState } from './page.svelte';

	const pageState = new PageState();

	const token = $derived(page.url.searchParams.get('token'));
	const state = $derived(page.url.searchParams.get('state'));

	$effect(() => {
		pageState.init(token, state);
	});

	$effect(() => {
		if (pageState.redirect) {
			window.location.href = pageState.redirect;
		}
	});
</script>

<main class="auth-page">
	<section class="auth-card">
		<h1>{locale.authTitle()}</h1>

		{#if pageState.loading}
			<p aria-busy="true">{locale.authLoading()}</p>
		{:else if pageState.error}
			<p>{locale.authError()}</p>
			<div class="actions">
				<Buttons>
					<Button type="button" onClick={pageState.handleRetry}>{locale.authTryAgain()}</Button>
					<Button type="secondary" onClick={pageState.handleContinueAnonymously}>
						{locale.authContinueAnonymously()}
					</Button>
				</Buttons>
			</div>
		{/if}
	</section>
</main>

<style>
	.auth-page {
		min-height: 100dvh;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: var(--gap);
		box-sizing: border-box;
	}

	.auth-card {
		width: 100%;
		max-width: 420px;
		padding: calc(var(--gap) * 2.5);
		box-sizing: border-box;
		text-align: center;
		display: flex;
		flex-direction: column;
		gap: calc(var(--gap) * 1.5);
	}

	h1 {
		margin: 0;
		font-size: var(--text-lg);
	}

	p {
		margin: 0;
	}

	.actions {
		display: flex;
		justify-content: center;
	}
</style>
