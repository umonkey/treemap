<script lang="ts">
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import BellIcon from '$lib/icons/BellIcon.svelte';
	import HomeIcon from '$lib/icons/HomeIcon.svelte';
	import SaveIcon from '$lib/icons/SaveIcon.svelte';
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import UserIcon from '$lib/icons/UserIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { mobileSidebarStore } from '$lib/stores/mobileSidebarStore.svelte';
	import { uploadStore } from '$lib/stores/upload.svelte';

	const toggleSidebar = () => {
		mobileSidebarStore.set(true);
	};
</script>

<nav class="mobile">
	<a href="/" title={locale.sideHome()}><div><HomeIcon /></div></a>
	<a href="/search" title={locale.sideSearch()}><div><SearchIcon /></div></a>
	<a href={routes.treeSaved()} title={locale.sideSaved()}><div><SaveIcon /></div></a>
	<a href={routes.treeUpdates()} title={locale.sideUpdates()}><div><BellIcon /></div></a>
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div class="nav-item" onclick={toggleSidebar}>
		<div>
			{#if uploadStore.uploading}
				<SpinnerIcon />
			{:else if authStore.isAuthenticated}
				<UserPic
					src={authStore.value?.user?.picture}
					name={authStore.value?.user?.name}
					alt="userpic"
					class="user-pic-nav"
				/>
			{:else}
				<UserIcon />
			{/if}
			{#if uploadStore.pending > 0}
				<span class="badge">{uploadStore.pending}</span>
			{/if}
		</div>
	</div>
</nav>

<style>
	nav {
		position: fixed;
		bottom: 0;
		width: 100%;
		height: var(--bottom-nav-height);
		padding-bottom: 0;
		line-height: var(--bottom-nav-height);
		text-align: center;

		display: flex;
		flex-direction: row;

		background-color: var(--color-bg);
		border-top: 1px solid var(--color-sep);

		z-index: var(--z-mobile-nav);

		a,
		.nav-item {
			display: block;
			align-content: center;
			color: inherit;
			cursor: pointer;

			line-height: 24px;

			flex-basis: 20%;
			flex-shrink: 0;
			flex-grow: 0;

			div {
				margin: 0 auto;
				width: 24px;
				height: 24px;
				position: relative;
			}
		}

		:global(.user-pic-nav) {
			width: 24px;
			height: 24px;
			border-radius: 50%;
		}

		.badge {
			position: absolute;
			top: 0;
			left: 100%;
			transform: translate(-50%, -50%);

			font-size: var(--text-xs);
			background-color: var(--color-primary);
			color: var(--color-primary-fg);
			padding: 0 var(--space-sm);
			border-radius: var(--radius-md);
		}
	}

	@media (min-width: 1024px) {
		nav {
			display: none;
		}
	}
</style>
