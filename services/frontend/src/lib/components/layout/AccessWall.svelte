<script lang="ts">
	import { settingsState } from '$lib/stores/settings.svelte';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import SignOutButton from '../../../routes/(app)/profile/SignOutButton.svelte';
	import { locale } from './AccessWall.lang';

	const { mode }: { mode: 'unauthenticated' | 'forbidden' } = $props();

	const title = $derived(
		settingsState.name ||
			(mode === 'unauthenticated' ? locale.fallbackTitle() : locale.forbiddenTitle())
	);
	const prompt = $derived(
		mode === 'unauthenticated' ? locale.unauthenticatedPrompt() : locale.forbiddenPrompt()
	);
</script>

<div class="access-wall">
	<div class="card">
		<h1>{title}</h1>

		{#if settingsState.description}
			<p class="description">{settingsState.description}</p>
		{/if}

		<p class="prompt">{prompt}</p>

		<div class="actions">
			{#if mode === 'unauthenticated'}
				<SignInButton />
			{:else}
				<SignOutButton />
			{/if}
		</div>
	</div>
</div>

<style>
	.access-wall {
		display: flex;
		align-items: center;
		justify-content: center;
		min-height: 100dvh;
		width: 100%;
		padding: var(--gap);
		box-sizing: border-box;
		background-color: var(--color-dialog-background);
	}

	.card {
		max-width: 440px;
		width: 100%;
		padding: calc(2 * var(--gap));
		text-align: center;
		display: flex;
		flex-direction: column;
		gap: calc(1.5 * var(--gap));
	}

	h1 {
		margin: 0;
		font-size: 1.75rem;
		font-weight: 600;
	}

	.description {
		margin: 0;
		line-height: 1.5;
		opacity: 0.85;
	}

	.prompt {
		margin: 0;
		font-size: 0.95rem;
		line-height: 1.5;
		color: var(--text-color-inactive);
	}

	.actions {
		display: flex;
		justify-content: center;
		margin-top: var(--gap);
	}
</style>
