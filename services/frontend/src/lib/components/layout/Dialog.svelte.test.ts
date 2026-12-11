import { goto } from '$app/navigation';
import { routes } from '$lib/routes';
import { render } from '@testing-library/svelte';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import Dialog from './Dialog.svelte';
import { DialogState } from './Dialog.svelte.ts';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

const mockedGoto = vi.mocked(goto);
const children = (() => 'body') as never;

describe('DialogState', () => {
	beforeEach(() => {
		mockedGoto.mockClear();
	});

	test('handleClose navigates home', async () => {
		const logic = new DialogState();

		await logic.handleClose();

		expect(mockedGoto).toHaveBeenCalledWith(routes.home());
	});
});

describe('Dialog overlay', () => {
	test('renders a dismiss backdrop by default', () => {
		const { container } = render(Dialog, { props: { title: 'Updates', children } });

		expect(container.querySelector('.backdrop')).not.toBeNull();
	});

	test('passes clicks through and omits the backdrop when nonblocking', () => {
		const { container } = render(Dialog, {
			props: { title: 'Updates', blocking: false, children }
		});

		expect(container.querySelector('.backdrop')).toBeNull();
		expect(container.querySelector('.overlay')?.classList.contains('nonblocking')).toBe(true);
		expect(container.querySelector('.dialog')?.classList.contains('nonblocking')).toBe(true);
	});
});
