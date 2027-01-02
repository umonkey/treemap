<script lang="ts">
	import Header from '$lib/ui/header/Header.svelte';
	import type { Snippet } from 'svelte';

	const { children, title, back, nopadding } = $props<{
		children: Snippet;
		title?: string;
		back?: boolean | string | undefined;
		nopadding?: boolean;
	}>();
</script>

<svelte:head>
	{#if title}
		<title>{title}</title>
	{/if}
</svelte:head>

{#if title}
	<Header {title} {back} />
{/if}

<div class="wide-page" class:padded={!nopadding} class:hastitle={!!title}>
	{@render children()}
</div>

<style>
	.wide-page {
		&.padded {
			padding: var(--space-sm);
		}
	}

	@media (max-width: 600px) {
		.wide-page {
			padding-top: var(--space-sm);
			padding-bottom: var(--space-sm);

			&.padded {
				padding-left: var(--space-sm);
				padding-right: var(--space-sm);
			}

			&.hastitle {
				padding-top: var(--space-12);
			}
		}
	}
</style>
