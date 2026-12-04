import { cleanup, fireEvent, render } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import UserPic from './UserPic.svelte';

describe('UserPic', () => {
	afterEach(() => {
		cleanup();
	});

	it('renders the image when src is provided', () => {
		const { container } = render(UserPic, {
			props: { src: 'https://example.com/user.jpg', name: 'Alice', alt: 'Alice' }
		});

		const img = container.querySelector('img');
		expect(img).not.toBeNull();
		expect(img?.getAttribute('src')).toBe('https://example.com/user.jpg');
		expect(img?.getAttribute('alt')).toBe('Alice');
		expect(container.querySelector('.userpic-fallback')).toBeNull();
	});

	it('renders the capitalized initial when src is missing', () => {
		const { container } = render(UserPic, {
			props: { src: null, name: 'alice', class: 'avatar' }
		});

		expect(container.querySelector('img')).toBeNull();
		const fallback = container.querySelector('.userpic-fallback.avatar');
		expect(fallback).not.toBeNull();
		expect(fallback?.textContent?.trim()).toBe('A');
	});

	it('renders ? when both src and name are missing', () => {
		const { container } = render(UserPic, {
			props: { src: null, name: null, class: 'avatar' }
		});

		expect(container.querySelector('.userpic-fallback.avatar')?.textContent?.trim()).toBe('?');
	});

	it('falls back to the capitalized initial when the image fails to load and recovers on src change', async () => {
		const { container, rerender } = render(UserPic, {
			props: { src: 'https://example.com/broken.jpg', name: 'bob', class: 'avatar' }
		});

		const img = container.querySelector('img');
		expect(img).not.toBeNull();
		await fireEvent.error(img as HTMLImageElement);

		expect(container.querySelector('img')).toBeNull();
		const fallback = container.querySelector('.userpic-fallback.avatar');
		expect(fallback).not.toBeNull();
		expect(fallback?.textContent?.trim()).toBe('B');

		await rerender({ src: 'https://example.com/fixed.jpg', name: 'bob', class: 'avatar' });

		const recovered = container.querySelector('img');
		expect(recovered).not.toBeNull();
		expect(recovered?.getAttribute('src')).toBe('https://example.com/fixed.jpg');
	});
});
