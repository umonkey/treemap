<script lang="ts">
	const {
		message,
		loading = false,
		error = false
	}: {
		message: string;
		loading?: boolean;
		error?: boolean;
	} = $props();
</script>

<p
	class="stats-message"
	class:error
	role={error ? 'alert' : undefined}
	aria-busy={loading ? 'true' : undefined}
>
	{message}
</p>

<style>
	.stats-message {
		margin: 0;
		padding: 28px 12px;
		text-align: center;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.stats-message.error {
		color: var(--color-danger);
	}
</style>
