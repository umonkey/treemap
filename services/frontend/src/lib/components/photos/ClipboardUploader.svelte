<script lang="ts">
	import type { UploadTarget } from '$lib/db';
	import { ClipboardUploader } from './ClipboardUploader.svelte.ts';

	const {
		treeId,
		targetType = 'tree',
		targetId = treeId ?? ''
	}: { treeId?: string; targetType?: UploadTarget; targetId?: string } = $props();

	const state = new ClipboardUploader();
</script>

<svelte:window onpaste={(event) => state.handlePaste(targetType, targetId, event)} />
