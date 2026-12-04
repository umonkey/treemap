<script lang="ts">
	import { page } from '$app/state';
	import CommentThread from '$lib/components/comments/CommentThread.svelte';
	import { locale } from './lang';

	const id = $derived(page.params.id as string);
</script>

<CommentThread entityType="tree" entityId={id} emptyMessage={locale.noProblemsReported()} />
