<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import MapPanel from '$lib/components/layout/MapPanel.svelte';
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import UserTabs from './components/UserTabs.svelte';
	import { USER_CONTEXT_KEY, UserLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new UserLayoutState();
	setContext(USER_CONTEXT_KEY, state);

	const id = $derived(page.params.id as string);

	const isRoot = $derived(page.url.pathname === routes.userDetails(id));

	$effect(() => state.init());

	$effect(() => {
		if (id) state.reload(id);
	});

	const title = $derived(
		state.userWithRights
			? `${state.userWithRights.user.name} — ${locale.appTitle()}`
			: locale.appTitle()
	);
</script>

<svelte:head>
	<title>{title}</title>
</svelte:head>

<MapPanel onClose={() => state.handleClose(isRoot)} nopadding>
	{#snippet header()}
		{#if state.userWithRights}
			{@const userWithRights = state.userWithRights}
			{@const user = userWithRights.user}

			<UserPic src={user.picture} name={user.name} alt={user.name} class="user-avatar" />
			<span class="name">{user.name}</span>
		{:else if state.error || state.statusCode === 404}
			<span class="name">{locale.userNotFound()}</span>
		{/if}
	{/snippet}

	{#if state.userWithRights}
		{@const userWithRights = state.userWithRights}

		<UserTabs {userWithRights} />

		<div class="content padded">
			{@render children()}
		</div>
	{:else if state.loading}
		<div class="loading-state"><SpinnerIcon /></div>
	{/if}
</MapPanel>

<style>
	.padded {
		padding: 0 var(--space-sm);
	}

	.content {
		display: flex;
		flex-direction: column;
		gap: var(--space-sm);
		min-height: 0;
		scrollbar-width: none;
	}

	.loading-state {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 100%;
		min-height: 100px;

		:global(svg) {
			width: 20px;
			height: 20px;
		}
	}

	.name {
		min-width: 0;
		font-weight: 600;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	:global(.user-avatar) {
		width: 36px;
		height: 36px;
		border-radius: 50%;
		flex-shrink: 0;
	}

	/**
	 * This is for desktops.
	 */
	@media (min-width: 1024px) {
		.content {
			overflow-y: auto;
		}
	}

	/**
	 * On mobile, the panel has a fixed height so switching tabs does not jump
	 * the layout; overflowing tab content scrolls internally.
	 **/
	@media screen and (max-width: 1023px) {
		.content {
			flex: 1 1 auto;
			min-height: 0;
			overflow-y: auto;
		}
	}
</style>
