<script lang="ts">
	import CloseIcon from '$lib/icons/CloseIcon.svelte';
	import DownloadIcon from '$lib/icons/DownloadIcon.svelte';
	import RightButton from '$lib/icons/RightButton.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { formatSpecies, formatState, shortDetails } from '$lib/utils/trees';
	import { locale } from './lang';
	import { SearchResultsSidebarLogic } from './SearchResultsSidebar.svelte.ts';
	import { mapLayerStore } from '$lib/stores/mapLayerStore.svelte';
	import { untrack } from 'svelte';
	import '$lib/styles/variables.css';

	const { query }: { query: string } = $props();

	const componentState = new SearchResultsSidebarLogic();

	$effect(() => {
		return componentState.init();
	});

	$effect(() => {
		const q = query;
		void mapLayerStore.missingQuery;
		untrack(() => {
			componentState.reload(q);
		});
	});
</script>

<div class="preview" class:loading={componentState.loading && componentState.trees.length === 0}>
	<div class="header">
		<div class="title">
			{#if componentState.query && (componentState.trees.length > 0 || !componentState.loading)}
				{locale.titleWithCount(componentState.trees.length)}
			{:else}
				{locale.title()}
			{/if}
		</div>
		{#if componentState.trees.length > 0}
			<button
				type="button"
				class="icon-btn download"
				aria-label={locale.download()}
				onclick={() => componentState.download()}
			>
				<DownloadIcon />
			</button>
		{/if}
		<button class="icon-btn close" aria-label={locale.close()} onclick={componentState.handleClose}>
			<CloseIcon />
		</button>
	</div>

	<div class="props">
		{#if componentState.loading && componentState.trees.length === 0}
			<div class="loading-state">
				<SpinnerIcon />
				<span>{locale.loading()}</span>
			</div>
		{:else if !componentState.query}
			<div class="line">
				<div class="value count">
					{locale.emptyQuery()}
				</div>
			</div>
		{:else if componentState.trees.length === 0}
			<div class="line">
				<div class="value count">
					{locale.noResults()}
				</div>
			</div>
		{/if}
	</div>

	{#if componentState.trees.length > 0}
		<ul class="trees">
			{#each componentState.trees as tree (tree.id)}
				{@const isSelected = componentState.selectedTreeId === tree.id}
				<li class="tree-item">
					<div
						class="tree-card state-{tree.state}"
						class:selected={isSelected}
						onclick={() => componentState.selectTree(tree)}
						onkeydown={(e) => {
							if (e.key === 'Enter' || e.key === ' ') {
								e.preventDefault();
								componentState.selectTree(tree);
							}
						}}
						role="button"
						tabindex="0"
						aria-pressed={isSelected}
					>
						<div class="tree-info">
							<div class="primary">
								{formatSpecies(tree.species)}
								<span class="state-label">{formatState(tree.state)}</span>
							</div>
							<div class="secondary">
								{shortDetails(tree)}
							</div>
						</div>
						<button
							type="button"
							class="preview-btn"
							aria-label={locale.preview()}
							onclick={(e) => componentState.navigateToPreview(e, tree.id)}
						>
							<RightButton />
						</button>
					</div>
				</li>
			{/each}
		</ul>
	{/if}
</div>

<style>
	.preview {
		z-index: 2;

		display: flex;
		flex-direction: column;
		gap: var(--space-sm);

		padding: var(--space-sm);
		line-height: 1.5em;

		/* Default positioning for small phones */
		position: fixed;
		bottom: 0px;

		width: 100%;
		min-height: 132px;
		box-sizing: border-box;
		background-color: var(--color-surface-1);
		border-top-left-radius: var(--radius-lg);
		border-top-right-radius: var(--radius-lg);
		border-right: 1px solid var(--color-border);

		.loading-state {
			display: flex;
			align-items: center;
			justify-content: center;
			gap: var(--space-sm);
			height: 100%;
			min-height: 60px;

			:global(svg) {
				width: 20px;
				height: 20px;
			}
		}

		.header {
			display: flex;
			flex-direction: row;
			align-items: center;

			.icon-btn {
				flex-basis: 30px;
				flex-grow: 0;
				flex-shrink: 0;

				width: 30px;
				height: 30px;
				cursor: pointer;

				display: flex;
				align-items: center;
				justify-content: center;

				background-color: transparent;
				border: none;
				color: var(--color-text);
				opacity: 0.5;
				text-decoration: none;

				&:hover {
					opacity: 1;
				}

				:global(svg) {
					width: 20px;
					height: 20px;
				}
			}
		}

		.title {
			flex-grow: 1;
			flex-shrink: 1;
			font-size: 120%;
			line-height: 30px;

			white-space: nowrap;
			overflow: hidden;
			text-overflow: ellipsis;
		}

		.props {
			opacity: 0.7;
			display: flex;
			flex-direction: column;
			gap: var(--space-xs);

			.line {
				white-space: nowrap;
				overflow: hidden;
				text-overflow: ellipsis;

				display: flex;
				flex-direction: row;
				align-items: center;
				gap: var(--space-sm);

				.value {
					word-break: break-word;
					overflow: hidden;
					text-overflow: ellipsis;
				}
			}
		}

		ul.trees {
			flex: 1 1 auto;
			min-height: 0;
			overflow-y: auto;
			margin: 0;
			padding: 0;
			list-style: none;
			display: flex;
			flex-direction: column;
			gap: var(--space-sm);

			.tree-item {
				.tree-card {
					display: flex;
					flex-direction: row;
					align-items: center;
					justify-content: space-between;
					gap: var(--space-sm);
					color: inherit;
					text-decoration: none;
					padding: var(--space-xs) var(--space-sm);
					border-radius: var(--radius-sm);
					border: 1px solid transparent;
					border-left: 4px solid transparent;
					background-color: var(--color-surface-2);
					cursor: pointer;

					&.selected {
						border-color: var(--color-border);
					}

					&.state-alive {
						border-left-color: var(--color-success);
					}

					&.state-error {
						border-left-color: var(--color-danger);
					}

					&.state-dead {
						border-left-color: var(--color-text-muted);
					}

					&.state-stump {
						border-left-color: var(--color-text);
					}

					&.state-gone,
					&.state-replaced {
						border-left-color: transparent;
					}

					&:hover {
						background-color: var(--color-surface-3);
					}

					.tree-info {
						flex: 1 1 auto;
						min-width: 0;
						display: flex;
						flex-direction: column;
						gap: var(--space-2xs);

						.primary {
							font-weight: 500;
							white-space: nowrap;
							overflow: hidden;
							text-overflow: ellipsis;

							.state-label {
								font-size: 80%;
								opacity: 0.5;
							}
						}

						.secondary {
							font-size: 85%;
							opacity: 0.7;
							white-space: nowrap;
							overflow: hidden;
							text-overflow: ellipsis;
						}
					}

					.preview-btn {
						display: none;
						align-items: center;
						justify-content: center;
						flex-shrink: 0;
						color: inherit;
						background: transparent;
						border: none;
						padding: 0;
						margin: 0;
						cursor: pointer;
						opacity: 0.7;

						:global(svg) {
							width: 24px;
							height: 24px;
						}

						&:hover {
							opacity: 1;
						}
					}

					&:hover,
					&:focus-within,
					&.selected {
						.preview-btn {
							display: flex;
						}
					}
				}
			}
		}
	}

	/* Make it narrow on large mobile devices */
	@media (min-width: 600px) and (max-width: 1023px) {
		.preview {
			width: 500px;
			left: calc((100vw - 500px) / 2);
			border-width: 0;
		}
	}

	/**
	 * This is for desktops.
	 */
	@media (min-width: 1024px) {
		.preview {
			position: fixed;
			top: 0;
			left: 0;
			width: var(--sidebar-width-desktop);
			height: 100vh;
			border-radius: 0px;
			border-left: 1px solid var(--color-sep);

			.title {
				display: flex;
				flex-direction: column;
				gap: var(--space-sm);
			}
		}
	}

	/** On mobile, positioned at bottom **/
	@media screen and (max-width: 1023px) {
		.preview {
			position: fixed;
			bottom: var(--bottom-nav-height);
			height: 40vh;
			padding-bottom: var(--space-sm);
			border-width: 0;

			animation: slideUp 0.2s ease-out;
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
