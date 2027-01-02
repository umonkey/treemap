<script lang="ts">
	import { settingsState } from '$lib/stores/settings.svelte';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import SignOutButton from '../../../routes/(app)/profile/SignOutButton.svelte';
	import { locale } from './AccessWall.lang';

	const { mode }: { mode: 'unauthenticated' | 'forbidden' | 'missing' } = $props();

	const title = $derived(
		mode === 'missing'
			? locale.missingTitle()
			: settingsState.name ||
					(mode === 'unauthenticated' ? locale.fallbackTitle() : locale.forbiddenTitle())
	);
	const prompt = $derived(
		mode === 'missing'
			? locale.missingPrompt()
			: mode === 'unauthenticated'
				? locale.unauthenticatedPrompt()
				: locale.forbiddenPrompt()
	);
</script>

<div class="access-wall">
	<div class="card">
		<h1>{title}</h1>

		{#if mode !== 'missing' && settingsState.description}
			<p class="description">{settingsState.description}</p>
		{/if}

		<p class="prompt">{prompt}</p>

		{#if mode !== 'missing'}
			<div class="actions">
				{#if mode === 'unauthenticated'}
					<SignInButton />
				{:else}
					<SignOutButton />
				{/if}
			</div>
		{/if}
	</div>
</div>

<style>
	.access-wall {
		display: flex;
		align-items: center;
		justify-content: center;
		min-height: 100dvh;
		width: 100%;
		padding: var(--space-sm);
		box-sizing: border-box;
		background-color: var(--color-surface-2);
	}

	.card {
		max-width: 440px;
		width: 100%;
		padding: var(--space-md);
		text-align: center;
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
	}

	h1 {
		margin: 0;
		font-size: var(--text-xl);
		font-weight: 600;
	}

	.description {
		margin: 0;
		line-height: 1.5;
		opacity: 0.85;
	}

	.prompt {
		margin: 0;
		font-size: var(--text-sm);
		line-height: 1.5;
		color: var(--color-text-muted);
	}

	.actions {
		display: flex;
		justify-content: center;
		margin-top: var(--space-sm);
	}
</style>
