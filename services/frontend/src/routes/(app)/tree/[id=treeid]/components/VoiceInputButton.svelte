<script lang="ts">
	import MicIcon from '$lib/icons/MicIcon.svelte';
	import SpinnerIcon from '$lib/icons/SpinnerIcon.svelte';
	import { authStore } from '$lib/stores/authStore.svelte';
	import { locale } from './VoiceInputButton.lang.ts';
	import { VoiceInputButtonLogic } from './VoiceInputButton.svelte.ts';

	const {
		entityType,
		entityId,
		onApplied
	}: { entityType: 'tree'; entityId: string; onApplied?: () => void } = $props();

	const state = new VoiceInputButtonLogic();
	const circumference = 2 * Math.PI * 15;

	const handlePointerDown = (event: PointerEvent) => {
		if (state.processing) {
			return;
		}

		event.preventDefault();
		(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
		void state.start(entityType, entityId, onApplied);
	};

	const releaseCapture = (event: PointerEvent) => {
		const target = event.currentTarget as HTMLElement;

		if (target.hasPointerCapture(event.pointerId)) {
			target.releasePointerCapture(event.pointerId);
		}
	};

	const handlePointerUp = (event: PointerEvent) => {
		releaseCapture(event);
		state.stop(entityType, entityId, onApplied);
	};

	const handlePointerCancel = (event: PointerEvent) => {
		releaseCapture(event);
		state.cancel();
	};

	const handleContextMenu = (event: MouseEvent) => {
		event.preventDefault();
	};

	$effect(() => {
		return () => state.cancel();
	});
</script>

{#if authStore.hasPermission('tree:create')}
	<button
		type="button"
		class="voice-btn"
		class:recording={state.recording}
		disabled={state.processing}
		aria-label={state.processing ? locale.processing() : locale.title()}
		title={state.processing ? locale.processing() : locale.title()}
		onpointerdown={handlePointerDown}
		onpointerup={handlePointerUp}
		onpointercancel={handlePointerCancel}
		oncontextmenu={handleContextMenu}
	>
		<svg class="ring" viewBox="0 0 36 36" aria-hidden="true">
			<circle class="ring-track" cx="18" cy="18" r="15" />
			<circle
				class="ring-fill"
				cx="18"
				cy="18"
				r="15"
				stroke-dasharray={circumference}
				stroke-dashoffset={circumference * (1 - state.progress)}
				transform="rotate(-90 18 18)"
			/>
		</svg>
		<span class="glyph">
			{#if state.processing}
				<SpinnerIcon />
			{:else}
				<MicIcon />
			{/if}
		</span>
	</button>
{/if}

<style>
	.voice-btn {
		position: relative;
		flex: 0 0 30px;
		width: 30px;
		height: 30px;
		padding: 0;
		box-sizing: border-box;
		display: flex;
		align-items: center;
		justify-content: center;
		border-radius: var(--radius-md);
		border: 1px solid var(--color-sep);
		background-color: var(--color-surface-2);
		color: var(--color-text);
		cursor: pointer;
		touch-action: none;
		user-select: none;
		-webkit-user-select: none;

		&:hover:not(:disabled) {
			background-color: var(--color-surface-3);
		}

		&:disabled {
			opacity: 0.5;
			cursor: not-allowed;
		}

		&.recording {
			color: var(--color-danger);
			border-color: color-mix(in srgb, var(--color-danger) 35%, transparent);
		}
	}

	.ring {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		pointer-events: none;
	}

	.ring-track {
		fill: none;
		stroke: var(--color-sep);
		stroke-width: 2;
	}

	.ring-fill {
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
	}

	.glyph {
		position: relative;
		width: 15px;
		height: 15px;
		display: flex;
		align-items: center;
		justify-content: center;
		pointer-events: none;
	}
</style>
