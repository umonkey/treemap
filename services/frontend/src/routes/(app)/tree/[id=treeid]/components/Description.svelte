<script lang="ts">
	const { text } = $props<{
		text: string | null;
	}>();
</script>

{#if text}
	<div class="description">
		<p class="formatted">{text}</p>
	</div>
{/if}

<style>
	.description {
		padding: 0 var(--space-sm);
		border-top: 1px solid var(--color-sep);

		p.formatted {
			white-space: pre-wrap;
		}
	}
</style>
