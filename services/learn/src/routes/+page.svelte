<script lang="ts">
	import ProgressBar from './ProgressBar.svelte';
	import Question from './Question.svelte';
	import Results from './Results.svelte';
	import SoundPlayer from './SoundPlayer.svelte';

	import { locale } from '$lib/locale';
	import { getRandomQuestions } from '$lib/questions';

	let questions = $state(getRandomQuestions());
	let idx = $state(0);
	let correct = $state(0);

	const onCorrect = () => {
		correct++;
		idx++;
	};

	const onWrong = () => {
		idx++;
	};

	const onRetry = () => {
		idx = 0;
		correct = 0;
		questions = getRandomQuestions();
	};
</script>

<svelte:head>
	<title>{locale.learnTitle()}</title>
	<meta name="robots" content="noindex" />
</svelte:head>

<article>
	<h1>{locale.learnTitle()}</h1>
	<ProgressBar total={questions.length} complete={idx} />

	{#if idx === questions.length}
		<Results {correct} total={questions.length} {onRetry} />
	{:else}
		<Question question={questions[idx]} {onCorrect} {onWrong} />
	{/if}

	<SoundPlayer />
</article>
