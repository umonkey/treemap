<script lang="ts">
	import { routes } from '$lib/routes';
	import { locale } from './lang';

	const { active } = $props<{
		active: string;
	}>();

	const tabs = $derived([
		{
			title: locale.profileTitle(),
			link: routes.profile(),
			active: active === 'profile'
		},
		{
			title: locale.settingsTitle(),
			link: routes.settings(),
			active: active === 'settings'
		}
	]);
</script>

<div class="profile-tabs" role="tablist">
	{#each tabs as tab (tab.link)}
		<a
			class="profile-tab"
			class:is-active={tab.active}
			href={tab.link}
			role="tab"
			aria-selected={tab.active}>{tab.title}</a
		>
	{/each}
</div>

<style>
	.profile-tabs {
		display: flex;
		gap: 4px;
		padding: 0 16px;
		border-bottom: 1px solid var(--border);
		background: var(--surface-solid);
	}

	.profile-tab {
		position: relative;
		display: inline-flex;
		align-items: center;
		height: 38px;
		padding: 0 12px;
		border: 0;
		background: transparent;
		color: var(--text-secondary);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		cursor: pointer;
		transition: color var(--duration-fast) var(--ease-standard);
	}

	.profile-tab:hover {
		color: var(--text-primary);
	}

	.profile-tab:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: -2px;
	}

	.profile-tab.is-active {
		color: var(--accent-text);
	}

	.profile-tab.is-active::after {
		content: '';
		position: absolute;
		left: 10px;
		right: 10px;
		bottom: 0;
		height: 2px;
		background: var(--accent);
		border-radius: 2px 2px 0 0;
	}

	@media screen and (max-width: 767px) {
		.profile-tabs {
			padding: 0 14px;
		}
	}
</style>
