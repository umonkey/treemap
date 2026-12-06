<script lang="ts">
	import { settingsState } from '$lib/stores/settings.svelte';
	import SignInButton from '$lib/ui/sign-in-button/SignInButton.svelte';
	import { locale } from './PrivateLoginWall.lang';
</script>

<div class="login-wall">
	<div class="card">
		<h1>{settingsState.name || locale.fallbackTitle()}</h1>

		{#if settingsState.description}
			<p class="description">{settingsState.description}</p>
		{/if}

		<p class="prompt">{locale.prompt()}</p>

		<div class="actions">
			<SignInButton />
		</div>
	</div>
</div>

<style>
	.login-wall {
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
		padding: calc(3 * var(--gap));
		border-radius: 12px;
		border: 1px solid var(--sep-color);
		background-color: var(--color-background, inherit);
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
