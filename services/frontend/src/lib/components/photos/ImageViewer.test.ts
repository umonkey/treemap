import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { afterEach, describe, expect, test, vi } from 'vitest';
import { pushState, replaceState } from '$app/navigation';
import type { IGalleryItem } from '$lib/types';
import ImageViewer from './ImageViewer.svelte';
import { ImageViewerLogic } from './ImageViewer.svelte.ts';
import { ViewerHashController, formatPhotoHash, parsePhotoHash } from './viewerHash';

vi.mock('$app/navigation', () => ({
	pushState: vi.fn(),
	replaceState: vi.fn()
}));

const item: IGalleryItem = {
	id: '1',
	small: 'small.jpg',
	large: 'large.jpg',
	label: 'Tree',
	description: '23.02.25 by Alice'
};

describe('ImageViewer', () => {
	afterEach(cleanup);

	test('calls onClose when Escape is pressed', async () => {
		const onClose = vi.fn();

		render(ImageViewer, { props: { item, onClose } });

		await fireEvent.keyDown(window, { key: 'Escape' });

		expect(onClose).toHaveBeenCalledTimes(1);
	});

	test('calls onClose when the backdrop is clicked', async () => {
		const onClose = vi.fn();
		const { getAllByLabelText } = render(ImageViewer, { props: { item, onClose } });

		await fireEvent.click(getAllByLabelText('Close')[0]);

		expect(onClose).toHaveBeenCalledTimes(1);
	});

	test('calls onClose when the close button is clicked', async () => {
		const onClose = vi.fn();
		const { getAllByLabelText } = render(ImageViewer, { props: { item, onClose } });

		await fireEvent.click(getAllByLabelText('Close')[1]);

		expect(onClose).toHaveBeenCalledTimes(1);
	});

	test('keeps its buttons from submitting a form', () => {
		const { getAllByLabelText } = render(ImageViewer, {
			props: { item, onClose: vi.fn() }
		});

		for (const button of getAllByLabelText('Close')) {
			expect(button.getAttribute('type')).toBe('button');
		}
	});

	test('renders plain description when author metadata is absent', () => {
		const onClose = vi.fn();
		const { getByText, queryByRole } = render(ImageViewer, { props: { item, onClose } });

		expect(getByText('23.02.25 by Alice')).toBeTruthy();
		expect(queryByRole('link')).toBeNull();
	});

	test('renders linked author name without calling onClose when clicked', async () => {
		const onClose = vi.fn();
		const attributedItem: IGalleryItem = {
			...item,
			authorId: 'user-42',
			authorName: 'Alice',
			dateLabel: '23.02.25'
		};

		const { getByRole, baseElement } = render(ImageViewer, {
			props: { item: attributedItem, onClose }
		});

		const link = getByRole('link', { name: 'Alice' });
		expect(link.getAttribute('href')).toBe('/user/user-42');
		expect(baseElement.querySelector('.caption')?.textContent?.trim()).toBe('23.02.25 by Alice');

		await fireEvent.click(link);
		expect(onClose).not.toHaveBeenCalled();
	});

	test('renders the attached object after the author', () => {
		const subjectItem: IGalleryItem = {
			...item,
			authorId: 'user-42',
			authorName: 'Alice',
			dateLabel: '23.02.25',
			subjectLabel: 'Platanus orientalis on Tamanyan str.',
			subjectHref: '/tree/10'
		};

		const { getByRole, baseElement } = render(ImageViewer, {
			props: { item: subjectItem, onClose: vi.fn() }
		});

		const link = getByRole('link', { name: 'Platanus orientalis on Tamanyan str.' });
		expect(link.getAttribute('href')).toBe('/tree/10');
		expect(baseElement.querySelector('.caption')?.textContent?.trim()).toBe(
			'23.02.25 by Alice, for Platanus orientalis on Tamanyan str.'
		);
	});

	test('navigates slides on ArrowLeft and ArrowRight', async () => {
		const slides: IGalleryItem[] = [
			{ ...item, id: '1', large: 'large-1.jpg' },
			{ ...item, id: '2', large: 'large-2.jpg' },
			{ ...item, id: '3', large: 'large-3.jpg' }
		];
		const onClose = vi.fn();
		const onSelect = vi.fn();

		render(ImageViewer, {
			props: { item: slides[1], slides, onClose, onSelect }
		});

		await fireEvent.keyDown(window, { key: 'ArrowLeft' });
		expect(onSelect).toHaveBeenCalledWith(slides[0]);

		await fireEvent.keyDown(window, { key: 'ArrowRight' });
		expect(onSelect).toHaveBeenCalledWith(slides[2]);
		expect(onSelect).toHaveBeenCalledTimes(2);
	});

	test('renders prev and next slide images in the track when slides has multiple items', () => {
		const slides: IGalleryItem[] = [
			{ ...item, id: '1', large: 'large-1.jpg', label: 'Prev Tree' },
			{ ...item, id: '2', large: 'large-2.jpg', label: 'Current Tree' },
			{ ...item, id: '3', large: 'large-3.jpg', label: 'Next Tree' }
		];
		const { baseElement } = render(ImageViewer, {
			props: { item: slides[1], slides, onClose: vi.fn() }
		});

		const prevImg = baseElement.querySelector('.slide.prev img') as HTMLImageElement | null;
		const currentImg = baseElement.querySelector('.slide.current img') as HTMLImageElement | null;
		const nextImg = baseElement.querySelector('.slide.next img') as HTMLImageElement | null;

		expect(prevImg?.getAttribute('src')).toBe('large-1.jpg');
		expect(currentImg?.getAttribute('src')).toBe('large-2.jpg');
		expect(nextImg?.getAttribute('src')).toBe('large-3.jpg');
	});
});

// jsdom has neither PointerEvent nor setPointerCapture, so pinch/drag/tap
// behavior is exercised against the logic class directly.
const fakeImage = () => ({ clientWidth: 800, clientHeight: 600 }) as unknown as HTMLImageElement;

const pointer = (id: number, x: number, y: number, pointerType = 'mouse') =>
	({
		pointerId: id,
		clientX: x,
		clientY: y,
		pointerType,
		currentTarget: { setPointerCapture: () => {} }
	}) as unknown as PointerEvent;

const wheel = (deltaY: number, x: number, y: number) =>
	({ deltaY, clientX: x, clientY: y, preventDefault: () => {} }) as unknown as WheelEvent;

const setViewport = (width: number, height: number) => {
	Object.defineProperty(window, 'innerWidth', { configurable: true, value: width });
	Object.defineProperty(window, 'innerHeight', { configurable: true, value: height });
};

describe('ImageViewerLogic', () => {
	afterEach(() => {
		vi.restoreAllMocks();
	});

	test('wheel up zooms in and wheel down clamps at 1x', () => {
		setViewport(1024, 768);
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());

		viewer.handleWheel(wheel(-100, 512, 384));
		expect(viewer.scale).toBeGreaterThan(1);

		for (let i = 0; i < 50; i++) viewer.handleWheel(wheel(1000, 512, 384));
		expect(viewer.scale).toBe(1);
		expect(viewer.offsetX).toBe(0);
		expect(viewer.offsetY).toBe(0);
	});

	test('zoom keeps the local coordinate under the focal point', () => {
		setViewport(1000, 800);
		const viewer = new ImageViewerLogic();
		viewer.bindImage({ clientWidth: 2000, clientHeight: 2000 } as unknown as HTMLImageElement);

		const cx = window.innerWidth / 2;
		const cy = window.innerHeight / 2;
		const focalX = 600;
		const focalY = 400;
		const before = {
			x: (focalX - cx - viewer.offsetX) / viewer.scale,
			y: (focalY - cy - viewer.offsetY) / viewer.scale
		};

		viewer.handleDblClick({ clientX: focalX, clientY: focalY } as MouseEvent);
		expect(viewer.scale).toBe(2);

		const after = {
			x: (focalX - cx - viewer.offsetX) / viewer.scale,
			y: (focalY - cy - viewer.offsetY) / viewer.scale
		};
		expect(after.x).toBeCloseTo(before.x);
		expect(after.y).toBeCloseTo(before.y);
	});

	test('pan is clamped to the scaled image bounds', () => {
		setViewport(1024, 768);
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());

		viewer.handleDblClick({ clientX: 512, clientY: 384 } as MouseEvent);
		expect(viewer.scale).toBe(2);

		viewer.handlePointerDown(pointer(1, 500, 500));
		viewer.handlePointerMove(pointer(1, 5000, 5000));

		expect(viewer.offsetX).toBe((800 * 2 - 1024) / 2);
		expect(viewer.offsetY).toBe((600 * 2 - 768) / 2);
	});

	test('single-pointer drag pans when zoomed', () => {
		setViewport(1024, 768);
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());

		viewer.handleDblClick({ clientX: 512, clientY: 384 } as MouseEvent);
		viewer.handlePointerDown(pointer(1, 500, 500));
		viewer.handlePointerMove(pointer(1, 550, 530));

		expect(viewer.offsetX).toBe(50);
		expect(viewer.offsetY).toBe(30);
		expect(viewer.dragging).toBe(true);
	});

	test('single-pointer drag does not pan at 1x', () => {
		setViewport(1024, 768);
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());

		viewer.handlePointerDown(pointer(1, 500, 500));
		viewer.handlePointerMove(pointer(1, 550, 530));

		expect(viewer.offsetX).toBe(0);
		expect(viewer.offsetY).toBe(0);
		expect(viewer.dragging).toBe(false);
	});

	test('pinch with two pointers moving apart zooms in', () => {
		setViewport(1024, 768);
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());

		viewer.handlePointerDown(pointer(1, 400, 400, 'touch'));
		viewer.handlePointerDown(pointer(2, 500, 400, 'touch'));
		viewer.handlePointerMove(pointer(2, 700, 400, 'touch'));

		expect(viewer.scale).toBeCloseTo(3);
	});

	test('double-tap toggles between 1x and 2x', () => {
		setViewport(1024, 768);
		let now = 10_000;
		vi.spyOn(performance, 'now').mockImplementation(() => now);

		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());

		const tap = () => {
			viewer.handlePointerDown(pointer(1, 512, 384, 'touch'));
			viewer.handlePointerUp(pointer(1, 512, 384, 'touch'));
		};

		tap();
		expect(viewer.scale).toBe(1);

		now += 100;
		tap();
		expect(viewer.scale).toBe(2);

		now += 100;
		tap();
		expect(viewer.scale).toBe(2);

		now += 100;
		tap();
		expect(viewer.scale).toBe(1);
	});

	test('reset restores the fit view', () => {
		setViewport(1024, 768);
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());

		viewer.handleDblClick({ clientX: 600, clientY: 300 } as MouseEvent);
		viewer.reset();

		expect(viewer.scale).toBe(1);
		expect(viewer.offsetX).toBe(0);
		expect(viewer.offsetY).toBe(0);
		expect(viewer.dragging).toBe(false);
	});

	test('horizontal swipe at 1x animates and selects next and previous slides', () => {
		vi.useFakeTimers();
		setViewport(1024, 768);
		const slides: IGalleryItem[] = [
			{ ...item, id: '1', large: 'large-1.jpg' },
			{ ...item, id: '2', large: 'large-2.jpg' },
			{ ...item, id: '3', large: 'large-3.jpg' }
		];
		const onSelect = vi.fn();
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());
		viewer.bind(vi.fn(), slides, '2', onSelect);

		// Swipe left -> animates to -innerWidth, then selects next slide on finish
		viewer.handlePointerDown(pointer(1, 500, 300, 'touch'));
		viewer.handlePointerMove(pointer(1, 380, 305, 'touch'));
		expect(viewer.swipeOffsetX).toBe(-120);
		viewer.handlePointerUp(pointer(1, 380, 305, 'touch'));
		expect(viewer.swipeTransitioning).toBe(true);
		expect(viewer.swipeOffsetX).toBe(-1024);
		expect(onSelect).not.toHaveBeenCalled();

		viewer.finishSwipeTransition();
		expect(onSelect).toHaveBeenCalledWith(slides[2]);
		expect(viewer.swipeTransitioning).toBe(false);
		expect(viewer.swipeOffsetX).toBe(0);

		// Swipe right -> animates to +innerWidth, then selects previous slide via timer
		viewer.handlePointerDown(pointer(1, 300, 300, 'touch'));
		viewer.handlePointerMove(pointer(1, 420, 305, 'touch'));
		expect(viewer.swipeOffsetX).toBe(120);
		viewer.handlePointerUp(pointer(1, 420, 305, 'touch'));
		expect(viewer.swipeTransitioning).toBe(true);
		expect(viewer.swipeOffsetX).toBe(1024);
		expect(onSelect).toHaveBeenCalledTimes(1);

		vi.advanceTimersByTime(220);
		expect(onSelect).toHaveBeenCalledWith(slides[0]);
		expect(viewer.swipeTransitioning).toBe(false);
		expect(viewer.swipeOffsetX).toBe(0);
		vi.useRealTimers();
	});

	test('short horizontal swipe snaps back without selecting a slide', () => {
		vi.useFakeTimers();
		setViewport(1024, 768);
		const slides: IGalleryItem[] = [
			{ ...item, id: '1', large: 'large-1.jpg' },
			{ ...item, id: '2', large: 'large-2.jpg' },
			{ ...item, id: '3', large: 'large-3.jpg' }
		];
		const onSelect = vi.fn();
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());
		viewer.bind(vi.fn(), slides, '2', onSelect);

		let now = 1000;
		vi.spyOn(performance, 'now').mockImplementation(() => now);
		viewer.handlePointerDown(pointer(1, 500, 300, 'touch'));
		now += 500;
		viewer.handlePointerMove(pointer(1, 485, 300, 'touch'));
		viewer.handlePointerUp(pointer(1, 485, 300, 'touch'));

		expect(viewer.swipeTransitioning).toBe(true);
		expect(viewer.swipeOffsetX).toBe(0);
		vi.advanceTimersByTime(220);
		expect(viewer.swipeTransitioning).toBe(false);
		expect(onSelect).not.toHaveBeenCalled();
		vi.useRealTimers();
	});

	test('horizontal swipe does not switch slides when zoomed', () => {
		setViewport(1024, 768);
		const slides: IGalleryItem[] = [
			{ ...item, id: '1', large: 'large-1.jpg' },
			{ ...item, id: '2', large: 'large-2.jpg' }
		];
		const onSelect = vi.fn();
		const viewer = new ImageViewerLogic();
		viewer.bindImage(fakeImage());
		viewer.bind(vi.fn(), slides, '1', onSelect);

		viewer.handleDblClick({ clientX: 512, clientY: 384 } as MouseEvent);
		expect(viewer.scale).toBe(2);

		viewer.handlePointerDown(pointer(1, 500, 300, 'touch'));
		viewer.handlePointerMove(pointer(1, 350, 300, 'touch'));
		viewer.handlePointerUp(pointer(1, 350, 300, 'touch'));

		expect(onSelect).not.toHaveBeenCalled();
		expect(viewer.swipeOffsetX).toBe(0);
	});
});

describe('viewerHash', () => {
	afterEach(() => {
		vi.clearAllMocks();
		window.location.hash = '';
	});

	test('parsePhotoHash and formatPhotoHash round-trip photo ids', () => {
		expect(formatPhotoHash('42')).toBe('#photo=42');
		expect(formatPhotoHash('a/b c')).toBe('#photo=a%2Fb%20c');

		expect(parsePhotoHash('#photo=42')).toBe('42');
		expect(parsePhotoHash('#photo=a%2Fb%20c')).toBe('a/b c');
		expect(parsePhotoHash('')).toBeNull();
		expect(parsePhotoHash('#other=42')).toBeNull();
		expect(parsePhotoHash('#photo=')).toBeNull();
		expect(parsePhotoHash('#photo=%E0%A4%A')).toBeNull();
	});

	test('ViewerHashController manages pushState, replaceState, and close', () => {
		const backSpy = vi.spyOn(window.history, 'back').mockImplementation(() => {});
		const controller = new ViewerHashController();

		controller.open('10');
		expect(pushState).toHaveBeenCalledWith('#photo=10', {});

		controller.select('11');
		expect(replaceState).toHaveBeenCalledWith('#photo=11', {});

		// Close after in-app open calls history.back()
		controller.close();
		expect(backSpy).toHaveBeenCalledTimes(1);

		// Close when opened directly via URL clears hash with replaceState
		controller.close();
		expect(replaceState).toHaveBeenLastCalledWith(
			window.location.pathname + window.location.search,
			{}
		);

		backSpy.mockRestore();
	});

	test('ViewerHashController.watch notifies on hashchange and popstate', () => {
		const controller = new ViewerHashController();
		const onHashId = vi.fn();
		const stop = controller.watch(onHashId);

		window.location.hash = '#photo=99';
		window.dispatchEvent(new HashChangeEvent('hashchange'));
		expect(onHashId).toHaveBeenLastCalledWith('99');

		window.location.hash = '';
		window.dispatchEvent(new PopStateEvent('popstate'));
		expect(onHashId).toHaveBeenLastCalledWith(null);

		stop();
	});
});
