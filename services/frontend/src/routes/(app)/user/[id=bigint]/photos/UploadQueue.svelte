<script lang="ts">
	import Button from '$lib/ui/button/Button.svelte';
	import Buttons from '$lib/ui/buttons/Buttons.svelte';
	import { onMount } from 'svelte';
	import { locale } from './lang';
	import { UploadQueueState } from './UploadQueue.svelte.ts';
	import UploadRow from './UploadRow.svelte';

	const queueState = new UploadQueueState();

	onMount(queueState.onMount);
</script>

<div class="upload-queue">
	{#if queueState.uploads.length > 0}
		<Buttons>
			<Button type="button" onClick={queueState.processQueue} nowrap>
				{locale.uploadsStart()}
			</Button>
			<Button type="secondary" onClick={queueState.restartQueue} nowrap>
				{locale.uploadsRestart()}
			</Button>
		</Buttons>

		<div class="uploads-grid">
			{#each queueState.uploads as upload (upload.id)}
				<UploadRow {upload} onMenu={queueState.openMenu} />
			{/each}
		</div>
	{/if}
</div>

<style>
	.upload-queue {
		margin-bottom: var(--space-md);
	}

	.uploads-grid {
		display: grid;
		grid-template-columns: repeat(3, 1fr);
		gap: var(--space-sm);
		margin-top: var(--space-md);
	}
</style>
