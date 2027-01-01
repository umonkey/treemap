<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { goto, routes } from '$lib/routes';
	import AuthWrapper from '$lib/ui/auth-wrapper/AuthWrapper.svelte';
	import { locale } from './lang';
	import { USERS_CONTEXT_KEY, UsersLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const layoutState = new UsersLayoutState();
	setContext(USERS_CONTEXT_KEY, layoutState);

	const path = $derived(page.url.pathname);
	const isList = $derived(path === '/tools/users');
	const isAdd = $derived(path === '/tools/users/add');
	const isEdit = $derived(path.endsWith('/edit'));
	const title = $derived.by(() => {
		if (isList) return locale.title();
		if (isAdd) return locale.inviteHeading();
		if (isEdit) return 'User Editor';
		return 'User Properties';
	});
</script>

<svelte:head>
	<title>{title} — {appLocale.appTitle()}</title>
</svelte:head>

{#snippet header()}
	<h2 class="users-title">{title}</h2>
	{#if isList && layoutState.count !== null}
		<span class="users-count">{layoutState.count}</span>
	{/if}
{/snippet}

<MapPanel
	onClose={() => goto(isAdd ? '/tools/users' : routes.home())}
	modal
	modalWidth={isAdd ? 520 : 920}
	modalHeight={isAdd ? 420 : 680}
	dividedHeader
	nopadding
	noScroll
	{header}
>
	<AuthWrapper permission="user:manage">
		{@render children()}
	</AuthWrapper>
</MapPanel>

<style>
	.users-title {
		margin: 0;
		font: inherit;
		letter-spacing: inherit;
	}

	.users-count {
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
</style>
