<script lang="ts">
	import { setContext } from 'svelte';
	import { page } from '$app/state';
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import { mapBottomPadding } from '$lib/components/map/mapBottomPadding';
	import SidebarSearchInput from '$lib/components/search/SidebarSearchInput.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { sidebarState } from '$lib/stores/sidebar.svelte';
	import UserTabs from './components/UserTabs.svelte';
	import { USER_CONTEXT_KEY, UserLayoutState } from './layout.svelte.ts';

	const { children } = $props();

	const state = new UserLayoutState();
	setContext(USER_CONTEXT_KEY, state);

	const id = $derived(page.params.id as string);

	$effect(() => {
		sidebarState.wide = false;
		return () => {
			sidebarState.wide = false;
		};
	});

	const isRoot = $derived(page.url.pathname === routes.userDetails(id));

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

<div class="user" class:loading={state.loading} use:mapBottomPadding>
	{#if state.userWithRights}
		{@const userWithRights = state.userWithRights}
		{@const user = userWithRights.user}

		<div class="search padded">
			<SidebarSearchInput
				value={state.query}
				onInput={state.handleInput}
				onSearch={state.handleSearch}
				onClose={() => state.handleClose(isRoot)}
			/>
		</div>

		<div class="header padded">
			<div class="title">
				<UserPic src={user.picture} name={user.name} alt={user.name} class="user-avatar" />
				<span class="name">{user.name}</span>
			</div>
			<button
				class="close"
				aria-label={locale.editCancel()}
				onclick={() => state.handleClose(isRoot)}><CloseIcon /></button
			>
		</div>

		<UserTabs {userWithRights} />

		<div class="content padded">
			{@render children()}
		</div>
	{:else if state.loading}
		<div class="loading-state"><SpinnerIcon /></div>
	{:else if state.error || state.statusCode === 404}
		<div class="search padded">
			<SidebarSearchInput
				value={state.query}
				onInput={state.handleInput}
				onSearch={state.handleSearch}
				onClose={() => state.handleClose(isRoot)}
			/>
		</div>

		<div class="header padded">
			<div class="title">
				<span class="name">{locale.userNotFound()}</span>
			</div>
			<button
				class="close"
				aria-label={locale.editCancel()}
				onclick={() => state.handleClose(isRoot)}><CloseIcon /></button
			>
		</div>
	{/if}
</div>

<style>
	.user {
		z-index: 2;

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);

		padding: var(--space-sm) 0;
		line-height: 1.5em;

		/* Default positioning for small phones */
		position: fixed;
		bottom: 0px;

		width: 100%;
		min-height: 132px;
		box-sizing: border-box;
		background-color: var(--color-surface-1);
		border-top-left-radius: var(--radius-md);
		border-top-right-radius: var(--radius-md);
		border-right: 1px solid var(--color-border);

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

		/* The search row is desktop-only. */
		.search {
			display: none;
		}

		.header {
			display: flex;
			flex-direction: row;
			align-items: center;
			gap: var(--space-xs);

			.close {
				flex-basis: 30px;
				flex-grow: 0;
				flex-shrink: 0;

				width: 30px;
				height: 30px;
				cursor: pointer;

				background-color: transparent;
				border: none;
				color: var(--color-text);
				opacity: 0.5;
			}
		}

		.title {
			flex-grow: 1;
			flex-shrink: 1;
			min-width: 0;
			display: flex;
			flex-direction: row;
			align-items: center;
			gap: var(--space-sm);
			font-size: 120%;
			line-height: 30px;

			:global(.user-avatar) {
				width: 36px;
				height: 36px;
				border-radius: 50%;
				flex-shrink: 0;
			}

			.name {
				min-width: 0;
				font-weight: 600;
				white-space: nowrap;
				overflow: hidden;
				text-overflow: ellipsis;
			}
		}
	}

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

	/* Make it narrow on large mobile devices */
	@media (min-width: 600px) and (max-width: 1023px) {
		.user {
			width: 500px;
			left: calc((100vw - 500px) / 2);
			border-width: 0;
		}
	}

	/**
	 * This is for desktops.
	 */
	@media (min-width: 1024px) {
		.user {
			position: fixed;
			top: 0;
			left: 0;
			width: var(--sidebar-width-desktop);
			height: 100vh;
			border-radius: 0px;
			border-left: 0;

			.title {
				margin-bottom: var(--space-sm);
			}

			/* The header icon actions move to the search row on desktop. */
			.header .close {
				display: none;
			}

			.search {
				display: block;
				margin-bottom: var(--space-md);
			}
		}

		.content {
			overflow-y: auto;
		}
	}

	/**
	 * On mobile, the panel has a fixed 50dvh height so switching tabs does not
	 * jump the layout; overflowing tab content scrolls internally.
	 **/
	@media screen and (max-width: 1023px) {
		.user {
			position: fixed;
			bottom: var(--bottom-nav-height);
			height: 50dvh;
			padding-bottom: var(--space-sm);
			border-width: 0;
			overflow: hidden;

			animation: slideUp 0.2s ease-out;

			.content {
				flex: 1 1 auto;
				min-height: 0;
				overflow-y: auto;
			}
		}
	}

	@keyframes slideUp {
		from {
			transform: translateY(100%);
		}
		to {
			transform: translateY(0);
		}
	}
</style>
