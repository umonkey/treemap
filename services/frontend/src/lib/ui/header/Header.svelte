<script lang="ts">
	import BackIcon from '$lib/icons/BackIcon.svelte';
	import BarsIcon from '$lib/icons/BarsIcon.svelte';
	import { goto } from '$lib/routes';
	import { mobileSidebarStore } from '$lib/stores/mobileSidebarStore';

	const { title, back = true } = $props<{
		title: string;
		back?: boolean | string | undefined;
	}>();

	const onBack = () => {
		if (back !== false && back !== true) {
			goto(back);
		} else {
			history.back();
		}
	};

	const onBars = () => {
		mobileSidebarStore.update((state) => !state);
	};
</script>

<div class="header">
	<div class="left">
		{#if back}
			<button type="button" class="icon" onclick={onBack}><BackIcon /></button>
		{/if}
	</div>
	<div class="title">{title}</div>
	<div class="right">
		<button type="button" class="icon bars" onclick={onBars}><BarsIcon /></button>
	</div>
</div>

<style>
	.header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0 var(--space-sm);
		border-bottom: 1px solid var(--color-sep);
		font-weight: 800;
		height: 40px;

		.left,
		.right {
			flex-basis: 30px;
			flex-grow: 0;
			flex-shrink: 0;
		}

		.title {
			flex-grow: 1;
			text-align: center;
		}
	}

	button {
		background: transparent;
		border: none;
		color: var(--color-text);
		display: block;
		cursor: pointer;

		&:focus-visible {
			outline: 2px solid var(--color-border-focus);
			outline-offset: 2px;
		}
	}

	button.icon {
		height: 30px;
		align-content: center;
	}

	button.bars {
		display: block;
	}

	/** Sticky header on phones **/
	@media screen and (max-width: 600px) {
		.header {
			position: fixed;
			top: 0;
			left: 0;
			width: 100%;
			box-sizing: border-box;
			background-color: var(--color-bg);
			z-index: 5;
		}
	}

	/* Hide burger menu on desktop */
	@media (min-width: 1024px) {
		button.bars {
			display: none;
		}
	}
</style>
