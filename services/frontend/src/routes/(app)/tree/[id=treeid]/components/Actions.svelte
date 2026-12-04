<script lang="ts">
	import { menuBus } from '$lib/buses/menuBus';
	import UserPic from '$lib/components/layout/UserPic.svelte';
	import { FEATURES } from '$lib/features';
	import HeartIcon from '$lib/icons/HeartIcon.svelte';
	import HeartSolidIcon from '$lib/icons/HeartSolidIcon.svelte';
	import OpenStreetMapIcon from '$lib/icons/OpenStreetMapIcon.svelte';
	import SaveIcon from '$lib/icons/SaveIcon.svelte';
	import SettingsIcon from '$lib/icons/SettingsIcon.svelte';
	import WikiIcon from '$lib/icons/WikipediaIcon.svelte';
	import { checkLike, like, unlike } from '$lib/likes';
	import { routes } from '$lib/routes';
	import { isLiked } from '$lib/stores/likeStore';
	import type { ISingleTree } from '$lib/types';
	import { onMount } from 'svelte';
	import { ActionsState } from './Actions.svelte.ts';
	import ShareButton from './ShareButton.svelte';

	const actionsState = new ActionsState();

	const { tree }: { tree: ISingleTree } = $props();

	const isTreeLiked = $derived($isLiked('tree', tree.id));

	const osmId = $derived.by(() => {
		const value = tree.tags?.find((tag) => tag.key === 'osm:id')?.value;
		const id = Number(value);
		return Number.isSafeInteger(id) && id > 0 ? id : null;
	});

	onMount(() => {
		checkLike('tree', tree.id);
		actionsState.reload(tree.id);
	});

	const onLike = async (e: Event) => {
		e.preventDefault();

		if (!isTreeLiked) {
			await like('tree', tree.id);
		} else {
			await unlike('tree', tree.id);
		}
	};

	const onMenu = (e: MouseEvent) => {
		menuBus.emit('show', { id: tree.id, x: e.clientX, y: e.clientY });
	};
</script>

<div class="actions">
	<div class="icon">
		<a href="/" class:liked={isTreeLiked} onclick={onLike}
			>{#if isTreeLiked}<HeartSolidIcon />{:else}<HeartIcon />{/if}</a
		>
	</div>

	{#if tree.species}
		<div class="icon">
			<a href="https://en.wikipedia.org/w/index.php?search={tree.species}" target="_blank">
				<WikiIcon />
			</a>
		</div>
	{/if}

	{#if osmId}
		<div class="icon">
			<a href={`https://www.openstreetmap.org/node/${osmId}`} target="_blank">
				<OpenStreetMapIcon />
			</a>
		</div>
	{/if}

	<div class="icon"><ShareButton id={tree.id} /></div>

	{#if FEATURES.bookmarks}
		<div class="icon"><SaveIcon /></div>
	{/if}

	<div class="icon">
		<button type="button" onclick={onMenu}><SettingsIcon /></button>
	</div>

	<div class="sep"></div>

	{#if actionsState.actors.length > 0}
		<a class="actors" href={routes.treeHistory(tree.id)}>
			{#each actionsState.actors as user (user.user.id)}
				<UserPic
					src={user.user.picture}
					name={user.user.name}
					alt={user.user.name}
					class="actor-pic"
				/>
			{/each}
		</a>
	{/if}
</div>

<style>
	.actions {
		display: flex;
		align-items: center;

		gap: calc(var(--gap) * 1.5);
		justify-content: left;
		margin: 0;
		padding: 0;

		.icon {
			width: 20px;
			height: 20px;
		}

		& > div {
			width: 30px;
			height: 30px;
			color: var(--icon-color-secondary);
			text-align: center;

			a {
				display: block;
				width: 100%;
				height: 100%;
			}
		}

		.sep {
			flex-grow: 1;
		}

		a {
			color: inherit;
		}

		.liked {
			color: #ff3040;
		}

		button {
			background: none;
			border: none;
			color: inherit;
			padding: 0;
			margin: 0;
			cursor: pointer;
			width: 100%;
			height: 100%;
		}
	}

	.actors {
		flex: 1 1 0;
		display: flex;
		justify-content: flex-end;
		height: 30px;

		:global(.userpic) {
			margin-left: -15px;
		}

		:global(.actor-pic) {
			width: 30px;
			height: 30px;
			object-fit: cover;
			object-position: center;
			border-radius: 50%;
			border: 2px solid #fff;
			box-sizing: border-box;
		}
	}
</style>
