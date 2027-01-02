<script lang="ts">
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import ToolGrid from '$lib/components/tools/ToolGrid.svelte';
	import BackIcon from '$lib/icons/BackIcon.svelte';
	import BellIcon from '$lib/icons/BellIcon.svelte';
	import GridIcon from '$lib/icons/GridIcon.svelte';
	import InstallIcon from '$lib/icons/InstallIcon.svelte';
	import SaveIcon from '$lib/icons/SaveIcon.svelte';
	import UserIcon from '$lib/icons/UserIcon.svelte';
	import { locale as appLocale } from '$lib/locale';
	import { routes } from '$lib/routes';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { pwaStore } from '$lib/stores/pwaStore.svelte';
	import { settingsState } from '$lib/stores/settings.svelte';
	import { uploadStore } from '$lib/stores/upload.svelte';
	import CloseOnEscape from '$lib/components/layout/CloseOnEscape.svelte';
	import { locale } from './MenuPopover.lang';
	import { MenuPopoverLogic } from './MenuPopover.svelte.ts';

	const { open, onClose }: { open: boolean; onClose: () => void } = $props();

	const componentState = new MenuPopoverLogic();

	// The search shell is fixed with its own stacking context, so the menu must
	// live outside it to sit above detail panels.
	const portal = (node: HTMLElement) => {
		document.body.appendChild(node);
		return {
			destroy() {
				node.remove();
			}
		};
	};

	$effect(() => {
		if (!open) {
			componentState.reset();
		}
	});
</script>

{#if open}
	<div use:portal>
		<CloseOnEscape {onClose} />
		<button class="backdrop" type="button" aria-label={appLocale.sideTools()} onclick={onClose}
		></button>

		<aside class="menu-popover" aria-label={locale.menuLabel()}>
			{#if componentState.view === 'main'}
				<div class="menu-view">
					<div class="menu-head">
						<h2 class="menu-title">{settingsState.name || appLocale.appTitle()}</h2>
					</div>

					{#if authStore.hasPermission('tree:create')}
						<a class="menu-primary-btn" href={routes.addTree()} onclick={onClose}>
							<svg
								width="17"
								height="17"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="2.2"
								stroke-linecap="round"
								aria-hidden="true"
							>
								<path d="M12 5v14M5 12h14" />
							</svg>
							<span>{locale.addTree()}</span>
						</a>
					{/if}

					<div class="menu-grid">
						<a class="menu-tile" href={routes.treeUpdates()} onclick={onClose}>
							<span class="tile-icon"><BellIcon /></span>
							<span>{locale.updates()}</span>
						</a>
						<a class="menu-tile" href={routes.treeSaved()} onclick={onClose}>
							<span class="tile-icon"><SaveIcon /></span>
							<span>{locale.bookmarks()}</span>
						</a>
						<button type="button" class="menu-tile" onclick={componentState.showTools}>
							<span class="tile-icon"><GridIcon /></span>
							<span>{locale.otherTools()}</span>
						</button>
						{#if authStore.isAuthenticated}
							<a class="menu-tile" href={routes.profile()} onclick={onClose}>
								<span class="tile-icon">
									<UserPic
										src={authStore.value?.user?.picture}
										name={authStore.value?.user?.name}
										alt="userpic"
									/>
								</span>
								<span>{locale.profile()}</span>
								{#if uploadStore.pending > 0}
									<span class="badge">{uploadStore.pending}</span>
								{/if}
							</a>
						{:else}
							<button
								type="button"
								class="menu-tile"
								onclick={() => componentState.signIn(onClose)}
							>
								<span class="tile-icon"><UserIcon /></span>
								<span>{locale.signIn()}</span>
							</button>
						{/if}
						{#if pwaStore.isInstallable}
							<button
								type="button"
								class="menu-tile"
								onclick={() => componentState.install(onClose)}
							>
								<span class="tile-icon"><InstallIcon /></span>
								<span>{locale.installApp()}</span>
							</button>
						{/if}
					</div>

					<nav class="menu-footer" aria-label="Footer links">
						<a
							href="https://github.com/KanachYerevan/kb/wiki/Mobile-Application"
							target="_blank"
							onclick={onClose}>{appLocale.sideAbout()}</a
						>
						<span aria-hidden="true">·</span>
						<a href="https://github.com/umonkey/treemap/issues" target="_blank" onclick={onClose}
							>{appLocale.sideBugs()}</a
						>
						<span aria-hidden="true">·</span>
						<a href={routes.privacy()} onclick={onClose}>{appLocale.sidePrivacy()}</a>
					</nav>
				</div>
			{:else}
				<div class="menu-view">
					<div class="menu-head">
						<button
							type="button"
							class="menu-back-btn"
							aria-label={locale.back()}
							onclick={componentState.showMain}
						>
							<BackIcon />
							<span>{locale.otherTools()}</span>
						</button>
					</div>
					<div class="other-tools-scroll">
						<ToolGrid onSelect={onClose} grouped />
					</div>
				</div>
			{/if}
		</aside>
	</div>
{/if}

<style>
	.backdrop {
		position: fixed;
		inset: 0;
		z-index: var(--z-menu-backdrop);
		background: transparent;
		border: 0;
		padding: 0;
		cursor: default;
	}

	.menu-popover {
		position: fixed;
		top: calc(var(--map-edge) + env(safe-area-inset-top) + var(--control-size) + 6px);
		left: calc(var(--map-edge) + env(safe-area-inset-left));
		width: min(340px, calc(100vw - var(--map-edge) * 2 - var(--control-size) - 10px));
		z-index: var(--z-menu);
		background: var(--surface);
		backdrop-filter: var(--blur-surface);
		-webkit-backdrop-filter: var(--blur-surface);
		border-radius: var(--radius-control);
		box-shadow: var(--shadow-lg);
		padding: 14px;
		display: flex;
		flex-direction: column;
		gap: 12px;
		text-align: left;
	}

	.menu-view {
		display: flex;
		flex-direction: column;
		gap: 12px;
	}

	.menu-head {
		display: flex;
		align-items: center;
		min-height: 24px;
	}

	.menu-title {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 700;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.menu-primary-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		height: 38px;
		border-radius: var(--radius-control);
		background: var(--accent);
		color: var(--color-primary-fg);
		font-size: var(--text-sm);
		font-weight: 600;
		text-decoration: none;
	}

	.menu-primary-btn:hover {
		background: var(--accent-hover);
	}

	.menu-grid {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 6px;
	}

	.menu-tile {
		position: relative;
		display: flex;
		align-items: center;
		gap: 8px;
		border: 0;
		border-radius: var(--radius-control);
		background: var(--surface-muted);
		color: var(--text-primary);
		padding: 9px 10px;
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		text-align: left;
		text-decoration: none;
	}

	.menu-tile:hover {
		background: var(--surface-hover);
	}

	.tile-icon {
		display: grid;
		place-items: center;
		width: 18px;
		height: 18px;
		flex: 0 0 auto;

		:global(svg) {
			width: 18px;
			height: 18px;
		}

		:global(img) {
			width: 18px;
			height: 18px;
			border-radius: 50%;
			object-fit: cover;
		}
	}

	.badge {
		position: absolute;
		top: 2px;
		right: 4px;
		font-size: var(--text-xs);
		background: var(--accent);
		color: var(--color-primary-fg);
		padding: 0 5px;
		border-radius: var(--radius-full);
	}

	.menu-footer {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		font-size: var(--text-xs);
		color: var(--text-muted);

		a {
			color: var(--text-muted);
			text-decoration: none;
		}

		a:hover {
			color: var(--accent-text);
		}
	}

	.menu-back-btn {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		border: 0;
		background: transparent;
		color: var(--text-primary);
		padding: 2px 4px 2px 0;
		font-size: var(--text-sm);
		font-weight: 700;
		cursor: pointer;
		border-radius: var(--radius-control);

		:global(svg) {
			width: 15px;
			height: 15px;
		}
	}

	.menu-back-btn:hover {
		color: var(--accent-text);
	}

	.other-tools-scroll {
		max-height: min(62dvh, 420px);
		overflow-y: auto;
		padding-right: 2px;
	}
</style>
