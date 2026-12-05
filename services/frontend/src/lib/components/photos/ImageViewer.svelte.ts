import type { IGalleryItem } from '$lib/types';

const MIN_SCALE = 1;
const MAX_SCALE = 5;
const DOUBLE_TAP_SCALE = 2;
const DOUBLE_TAP_MS = 300;
const TAP_MOVE_THRESHOLD = 10;
const SWIPE_MAX_THRESHOLD_PX = 80;
const SWIPE_VIEWPORT_RATIO = 0.2;
const SWIPE_VELOCITY_THRESHOLD = 0.4;
const SWIPE_MIN_FLICK_PX = 20;
const SWIPE_EDGE_RESISTANCE = 0.3;

type SwipeMode = 'undecided' | 'horizontal' | 'vertical' | null;

export class ImageViewerLogic {
	onClose: () => void = () => {};
	onSelect: ((item: IGalleryItem) => void) | undefined = undefined;

	slides = $state.raw<IGalleryItem[]>([]);
	currentId = $state('');
	scale = $state(1);
	offsetX = $state(0);
	offsetY = $state(0);
	swipeOffsetX = $state(0);
	swipeTransitioning = $state(false);
	dragging = $state(false);
	canPan = $derived(this.scale > 1);
	currentIndex = $derived(this.slides.findIndex((s) => s.id === this.currentId));
	hasPrev = $derived(this.currentIndex > 0);
	hasNext = $derived(this.currentIndex >= 0 && this.currentIndex < this.slides.length - 1);
	prevItem = $derived(this.hasPrev ? this.slides[this.currentIndex - 1] : null);
	nextItem = $derived(this.hasNext ? this.slides[this.currentIndex + 1] : null);

	private imageEl: HTMLImageElement | null = null;
	private pointers = new Map<number, { x: number; y: number }>();
	private lastPanX = 0;
	private lastPanY = 0;
	private moved = 0;
	private lastTapTime = 0;
	private pinchStartScale = 1;
	private pinchStartDistance = 0;
	private pinchStartMidX = 0;
	private pinchStartMidY = 0;
	private pinchStartOffsetX = 0;
	private pinchStartOffsetY = 0;
	private swipeStartX = 0;
	private swipeStartY = 0;
	private swipeStartTime = 0;
	private swipeMode: SwipeMode = null;
	private pendingDirection: 'prev' | 'next' | null = null;
	private swipeTimer: ReturnType<typeof setTimeout> | undefined;

	bind = (
		onClose: () => void,
		slides: IGalleryItem[] = [],
		currentId = '',
		onSelect?: (item: IGalleryItem) => void
	) => {
		this.onClose = onClose;
		this.slides = slides;
		this.currentId = currentId;
		this.onSelect = onSelect;
	};

	bindImage = (el: HTMLImageElement | null) => {
		this.imageEl = el;
	};

	prev = () => {
		if (!this.hasPrev) return;
		this.onSelect?.(this.slides[this.currentIndex - 1]);
	};

	next = () => {
		if (!this.hasNext) return;
		this.onSelect?.(this.slides[this.currentIndex + 1]);
	};

	handleKeydown = (event: KeyboardEvent) => {
		if (event.key === 'Escape') this.onClose();
		else if (event.key === 'ArrowLeft') this.prev();
		else if (event.key === 'ArrowRight') this.next();
	};

	reset = () => {
		this.clearSwipeTimer();
		this.scale = 1;
		this.offsetX = 0;
		this.offsetY = 0;
		this.swipeOffsetX = 0;
		this.swipeTransitioning = false;
		this.pendingDirection = null;
		this.swipeMode = null;
		this.dragging = false;
		this.pointers.clear();
		this.moved = 0;
		this.lastTapTime = 0;
	};

	finishSwipeTransition = () => {
		this.clearSwipeTimer();
		if (!this.swipeTransitioning && !this.pendingDirection) return;
		const dir = this.pendingDirection;
		this.pendingDirection = null;
		this.swipeTransitioning = false;
		this.swipeOffsetX = 0;
		if (dir === 'next') this.next();
		else if (dir === 'prev') this.prev();
	};

	handleResize = () => this.clampOffsets();

	handleWheel = (event: WheelEvent) => {
		event.preventDefault();
		const factor = Math.exp(-event.deltaY * 0.0015);
		this.zoomTo(this.scale * factor, event.clientX, event.clientY);
	};

	handleDblClick = (event: MouseEvent) => {
		this.toggleZoomAt(event.clientX, event.clientY);
	};

	handlePointerDown = (event: PointerEvent) => {
		if (this.swipeTransitioning) {
			this.clearSwipeTimer();
			this.swipeTransitioning = false;
			this.pendingDirection = null;
		}
		(event.currentTarget as HTMLElement | null)?.setPointerCapture?.(event.pointerId);
		this.pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
		this.moved = 0;

		if (this.pointers.size === 1) {
			this.lastPanX = event.clientX;
			this.lastPanY = event.clientY;
			this.dragging = this.scale > 1;
			if (this.scale === 1 && this.slides.length > 1) {
				this.swipeStartX = event.clientX;
				this.swipeStartY = event.clientY;
				this.swipeStartTime = performance.now();
				this.swipeMode = 'undecided';
				this.swipeOffsetX = 0;
			}
		} else if (this.pointers.size === 2) {
			this.dragging = false;
			this.swipeMode = null;
			this.swipeOffsetX = 0;
			const mid = this.pointerMidpoint();
			this.pinchStartScale = this.scale;
			this.pinchStartDistance = this.pointerDistance();
			this.pinchStartMidX = mid.x;
			this.pinchStartMidY = mid.y;
			this.pinchStartOffsetX = this.offsetX;
			this.pinchStartOffsetY = this.offsetY;
		}
	};

	handlePointerMove = (event: PointerEvent) => {
		if (!this.pointers.has(event.pointerId)) return;
		this.pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });

		if (this.pointers.size === 1 && this.scale > 1) {
			const dx = event.clientX - this.lastPanX;
			const dy = event.clientY - this.lastPanY;
			this.moved += Math.abs(dx) + Math.abs(dy);
			this.offsetX += dx;
			this.offsetY += dy;
			this.lastPanX = event.clientX;
			this.lastPanY = event.clientY;
			this.clampOffsets();
		} else if (this.pointers.size === 1 && this.scale === 1 && this.swipeMode !== null) {
			const dx = event.clientX - this.swipeStartX;
			const dy = event.clientY - this.swipeStartY;
			const dist = Math.hypot(dx, dy);
			this.moved = Math.max(this.moved, dist);

			if (this.swipeMode === 'undecided' && dist >= TAP_MOVE_THRESHOLD) {
				this.swipeMode = Math.abs(dx) > Math.abs(dy) ? 'horizontal' : 'vertical';
			}

			if (this.swipeMode === 'horizontal') {
				const resisting = (dx > 0 && !this.hasPrev) || (dx < 0 && !this.hasNext);
				this.swipeOffsetX = resisting ? dx * SWIPE_EDGE_RESISTANCE : dx;
			}
		} else if (this.pointers.size === 2) {
			this.moved = Infinity; // a pinch is never a tap
			this.updatePinch();
		}
	};

	handlePointerUp = (event: PointerEvent) => {
		const wasSingle = this.pointers.size === 1;
		this.pointers.delete(event.pointerId);

		if (this.pointers.size === 1) {
			const [p] = [...this.pointers.values()];
			this.lastPanX = p.x;
			this.lastPanY = p.y;
		}

		if (this.pointers.size > 0) return;

		this.dragging = false;

		if (this.swipeMode === 'horizontal') {
			const dx = this.swipeOffsetX;
			const elapsedMs = Math.max(1, performance.now() - this.swipeStartTime);
			const distance = Math.abs(dx);
			const threshold = Math.min(window.innerWidth * SWIPE_VIEWPORT_RATIO, SWIPE_MAX_THRESHOLD_PX);
			const velocity = distance / elapsedMs;
			const shouldSwitch =
				event.type !== 'pointercancel' &&
				(distance >= threshold ||
					(velocity >= SWIPE_VELOCITY_THRESHOLD && distance > SWIPE_MIN_FLICK_PX));

			if (shouldSwitch && dx < 0 && this.hasNext) {
				this.swipeTransitioning = true;
				this.pendingDirection = 'next';
				this.swipeOffsetX = -window.innerWidth;
				this.scheduleSwipeFinish();
			} else if (shouldSwitch && dx > 0 && this.hasPrev) {
				this.swipeTransitioning = true;
				this.pendingDirection = 'prev';
				this.swipeOffsetX = window.innerWidth;
				this.scheduleSwipeFinish();
			} else if (this.swipeOffsetX !== 0) {
				this.swipeTransitioning = true;
				this.pendingDirection = null;
				this.swipeOffsetX = 0;
				this.scheduleSwipeFinish();
			}
		}

		this.swipeMode = null;

		if (event.pointerType === 'touch' && wasSingle && this.moved < TAP_MOVE_THRESHOLD) {
			const now = performance.now();
			if (now - this.lastTapTime < DOUBLE_TAP_MS) {
				this.lastTapTime = 0;
				this.toggleZoomAt(event.clientX, event.clientY);
			} else {
				this.lastTapTime = now;
			}
		}
	};

	private clearSwipeTimer = () => {
		if (this.swipeTimer !== undefined) {
			clearTimeout(this.swipeTimer);
			this.swipeTimer = undefined;
		}
	};

	private scheduleSwipeFinish = () => {
		this.clearSwipeTimer();
		this.swipeTimer = setTimeout(this.finishSwipeTransition, 220);
	};

	private clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

	private clampOffsets = () => {
		const vw = window.innerWidth;
		const vh = window.innerHeight;
		const w = (this.imageEl?.clientWidth ?? 0) * this.scale;
		const h = (this.imageEl?.clientHeight ?? 0) * this.scale;
		const maxX = Math.max(0, (w - vw) / 2);
		const maxY = Math.max(0, (h - vh) / 2);
		this.offsetX = this.clamp(this.offsetX, -maxX, maxX);
		this.offsetY = this.clamp(this.offsetY, -maxY, maxY);
	};

	private zoomTo = (targetScale: number, focalX: number, focalY: number) => {
		const s = this.scale;
		const next = this.clamp(targetScale, MIN_SCALE, MAX_SCALE);
		const cx = window.innerWidth / 2;
		const cy = window.innerHeight / 2;
		const px = (focalX - cx - this.offsetX) / s;
		const py = (focalY - cy - this.offsetY) / s;
		this.scale = next;
		this.offsetX += (s - next) * px;
		this.offsetY += (s - next) * py;
		this.clampOffsets();
	};

	private toggleZoomAt = (x: number, y: number) => {
		if (this.scale > 1) this.reset();
		else this.zoomTo(DOUBLE_TAP_SCALE, x, y);
	};

	private updatePinch = () => {
		const dist = this.pointerDistance();
		const mid = this.pointerMidpoint();
		const next = this.clamp(
			this.pinchStartScale * (dist / this.pinchStartDistance || 1),
			MIN_SCALE,
			MAX_SCALE
		);
		const cx = window.innerWidth / 2;
		const cy = window.innerHeight / 2;
		// Local point under the pinch-start midpoint, in pre-scale image coordinates.
		const px = (this.pinchStartMidX - cx - this.pinchStartOffsetX) / this.pinchStartScale;
		const py = (this.pinchStartMidY - cy - this.pinchStartOffsetY) / this.pinchStartScale;
		// Keep that local point under the *current* midpoint (zoom + pan together).
		this.scale = next;
		this.offsetX = mid.x - cx - next * px;
		this.offsetY = mid.y - cy - next * py;
		this.clampOffsets();
	};

	private pointerDistance = () => {
		const [a, b] = [...this.pointers.values()];
		return Math.hypot(a.x - b.x, a.y - b.y);
	};

	private pointerMidpoint = () => {
		const pts = [...this.pointers.values()];
		const x = pts.reduce((sum, p) => sum + p.x, 0) / pts.length;
		const y = pts.reduce((sum, p) => sum + p.y, 0) / pts.length;
		return { x, y };
	};
}
