<script lang="ts">
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import SidebarSearchInput from '$lib/components/search/SidebarSearchInput.svelte';
	import BellIcon from '$lib/icons/BellIcon.svelte';
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import GridIcon from '$lib/icons/GridIcon.svelte';
	import HomeIcon from '$lib/icons/HomeIcon.svelte';
	import InstallIcon from '$lib/icons/InstallIcon.svelte';
	import SaveIcon from '$lib/icons/SaveIcon.svelte';
	import SearchIcon from '$lib/icons/SearchIcon.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { locale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore, isAuthenticated } from '$lib/stores/authStore';
	import { isSidebarVisible } from '$lib/stores/mobileSidebarStore';
	import { isInstallable } from '$lib/stores/pwaStore';
	import { settingsState } from '$lib/stores/settings.svelte';
	import { uploadStore } from '$lib/stores/upload';
	import { componentState } from './LeftSidebar.svelte.ts';
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
	class="overlay"
	class:visible={!!$isSidebarVisible}
	onclick={componentState.handleOverlayClick}
>
	<div class="canvas">
		<div class="mobile-header">
			<button class="close-btn" onclick={componentState.close}>
				<CloseIcon />
			</button>
		</div>

		<div class="search">
			<SidebarSearchInput
				value={componentState.query}
				onInput={componentState.handleInput}
				onSearch={componentState.handleSearch}
				onClose={componentState.handleClose}
			/>
		</div>

		<ul>
			<li>
				<a href={routes.home()} onclick={componentState.close}>
					<span class="icon"><HomeIcon /></span>
					<span>{locale.sideHome()}</span>
				</a>
			</li>
			<li>
				<a href={routes.search()} onclick={componentState.close}>
					<span class="icon"><SearchIcon /></span>
					<span>{locale.sideSearch()}</span>
				</a>
			</li>
			<li>
				<a href={routes.treeUpdates()} onclick={componentState.close}>
					<span class="icon"><BellIcon /></span>
					<span>{locale.sideUpdates()}</span>
				</a>
			</li>
			<li>
				<a href={routes.treeSaved()} onclick={componentState.close}>
					<span class="icon"><SaveIcon /></span>
					<span>{locale.sideSaved()}</span>
				</a>
			</li>
			{#if $isInstallable}
				<li>
					<button class="menu-item" onclick={componentState.install}>
						<span class="icon"><InstallIcon /></span>
						<span>{locale.sideInstallApp()}</span>
					</button>
				</li>
			{/if}
			<li>
				<a href={routes.tools()} onclick={componentState.close}>
					<span class="icon"><GridIcon /></span>
					<span>{locale.sideTools()}</span>
				</a>
			</li>
			<li>
				{#if $isAuthenticated}
					<a href={routes.profile()} onclick={componentState.close}>
						{@render profileIcon()}
						<span>{locale.sideProfile()}</span>
					</a>
				{:else}
					<button type="button" class="menu-item" onclick={componentState.signIn}>
						{@render profileIcon()}
						<span>{locale.sideSignIn()}</span>
					</button>
				{/if}
			</li>
		</ul>

		<div class="sep"></div>

		<div class="bottom">
			<div class="instance">
				{#if settingsState.name}
					<p class="instance-name">{settingsState.name}</p>
				{/if}
			</div>

			<div class="links">
				<a
					href="https://github.com/KanachYerevan/kb/wiki/Mobile-Application"
					target="_blank"
					onclick={componentState.close}>{locale.sideAbout()}</a
				>
				&middot;
				<a
					href="https://github.com/umonkey/treemap/issues"
					target="_blank"
					onclick={componentState.close}>{locale.sideBugs()}</a
				>
				&middot;
				<a href={routes.privacy()} onclick={componentState.close}>{locale.sidePrivacy()}</a>
			</div>
		</div>
	</div>
</div>

{#snippet profileIcon()}
	<span class="icon">
		{#if $uploadStore.uploading}
			<SpinnerIcon />
		{:else}
			<UserPic
				src={$authStore?.user?.picture}
				name={$authStore?.user?.name}
				alt="userpic"
				class="user-pic-sidebar"
			/>
		{/if}
		{#if $uploadStore.pending > 0}
			<span class="badge">{$uploadStore.pending}</span>
		{/if}
	</span>
{/snippet}

<style>
	.canvas {
		height: 100dvh;
		width: var(--sidebar-width-desktop);
		position: fixed;
		top: 0;
		left: 0;
		box-sizing: border-box;

		background-color: var(--color-surface-1);

		display: flex;
		flex-direction: column;
		gap: var(--space-md);

		padding: var(--space-sm);
		padding-bottom: var(--space-md);
		border-right: 1px solid var(--color-sep);

		text-align: left;
		font-size: var(--text-md);

		color: var(--color-text);

		.mobile-header {
			display: none;
		}

		.search {
			display: none;
		}

		ul {
			margin: 0;
			padding: 0;
			list-style-type: none;
			flex: 0 0;

			a,
			button.menu-item {
				display: flex;
				flex-direction: row;
				align-items: center;
				gap: var(--space-sm);
				line-height: 24px;
				color: inherit;
				text-decoration: none;
				padding: var(--space-sm) 0;
				margin-bottom: var(--space-sm);
				background: none;
				border: none;
				width: 100%;
				text-align: left;
				font: inherit;
				cursor: pointer;
			}

			a {
				cursor: pointer;
			}

			.icon {
				flex-basis: 30px;
				flex-shrink: 0;
				flex-grow: 0;
				height: 24px;
				width: 24px;
				position: relative;
			}

			:global(.user-pic-sidebar) {
				width: 24px;
				height: 24px;
				border-radius: 50%;
				margin-left: var(--space-xs);
			}
		}

		.bottom {
			flex-grow: 0;
			flex-shrink: 0;
			text-align: center;

			display: flex;
			flex-direction: column;
			gap: var(--space-md);
			align-items: center;
		}

		.instance {
			width: 100%;
			font-size: var(--text-sm);
			min-height: 1.3em;
			display: flex;
			align-items: center;
			justify-content: center;
		}

		.instance-name {
			margin: 0;
			font-weight: 600;
			line-height: 1.3;
			overflow-wrap: anywhere;
		}

		.links {
			font-size: var(--text-xs);
			text-align: center;
			opacity: 0.5;

			a {
				color: inherit;
				text-decoration: underline;
			}
		}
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

	.sep {
		flex: 1 1;
	}

	/** Hide by default on small screens. **/
	@media screen and (max-width: 1023px) {
		.overlay {
			animation: fadeIn 0.2s ease-in-out;
			display: none;
			position: fixed;
			top: 0;
			left: 0;
			width: 100vw;
			height: 100dvh;
			background-color: var(--color-scrim);
			backdrop-filter: blur(2px);

			&.visible {
				display: block;
			}
		}

		.canvas {
			width: 100vw;
			height: auto;
			top: auto;
			bottom: 0;
			border-right: none;
			border-radius: var(--radius-lg) var(--radius-lg) 0 0;
			padding: var(--space-sm);
			padding-bottom: var(--space-md);
			animation: slideUp 0.2s ease-out;

			.mobile-header {
				position: absolute;
				top: var(--space-sm);
				right: var(--space-sm);
				z-index: 1;
				display: block;

				.close-btn {
					background-color: transparent;
					border: none;
					color: var(--color-text);
					width: 30px;
					height: 30px;
					padding: 0 var(--space-xs);
					cursor: pointer;
					opacity: 0.5;
				}
			}

			.instance {
				display: none;
			}

			ul {
				padding-bottom: var(--space-sm);
			}
		}

		.sep {
			display: none;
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

	/** Must be belog the preview on desktop, above on mobile. **/
	.overlay {
		z-index: var(--z-learn-result);
	}

	@media screen and (min-width: 1024px) {
		.canvas .search {
			display: block;
			padding: 0;
		}

		.overlay {
			z-index: 1;
		}
	}
</style>
