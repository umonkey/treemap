<script lang="ts">
	import { locale } from '$lib/locale';
	import { recordRound, type Progress } from '$lib/progress';
	import { soundBus } from '$lib/soundBus';
	import { onMount } from 'svelte';

	const {
		correct,
		total,
		onRetry
	}: {
		correct: number;
		total: number;
		onRetry: () => void;
	} = $props();

	let progress = $state<Progress | null>(null);

	const title = (): string => {
		const rate = correct / total;

		if (rate === 1.0) {
			return locale.learnPerfect();
		}

		if (rate >= 0.8) {
			return locale.learnGreat();
		}

		if (rate >= 0.5) {
			return locale.learnGood();
		}

		return locale.learnBad();
	};

	onMount(() => {
		soundBus.emit('finished');
		progress = recordRound(correct / total);
	});
</script>

<h1>{title()}</h1>
<p>{locale.learnScore(correct, total)}</p>
{#if progress && progress.rounds > 1}
	<p>{locale.learnBest(Math.round(progress.bestRate * total), total)}</p>
{/if}
<button type="button" class="button" onclick={onRetry}>{locale.learnRetry()}</button>

<style>
	button {
		background-color: var(--form-background);
		color: var(--color);
		border: solid 1px var(--sep-color);
		padding: var(--gap);
		border-radius: 6px;
		cursor: pointer;
	}
</style>
