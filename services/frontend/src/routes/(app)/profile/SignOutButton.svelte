<script lang="ts">
	import { locale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';

	const onClick = () => {
		authStore.set(undefined);
		goto(routes.home());
	};
</script>

<button type="button" class="profile-btn" onclick={onClick}>{locale.signOut()}</button>

<style>
	.profile-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		height: 32px;
		padding: 0 12px;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-control);
		background: var(--surface-solid);
		color: var(--text-primary);
		font-family: inherit;
		font-size: var(--text-xs);
		font-weight: 600;
		line-height: 1;
		white-space: nowrap;
		cursor: pointer;
		transition:
			background var(--duration-fast) var(--ease-standard),
			border-color var(--duration-fast) var(--ease-standard);
	}

	.profile-btn:hover {
		background: var(--surface-hover);
		border-color: var(--border-strong);
	}

	.profile-btn:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}
</style>
