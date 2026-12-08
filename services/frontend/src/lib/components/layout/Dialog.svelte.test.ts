import { goto } from '$app/navigation';
import { routes } from '$lib/routes';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import { DialogState } from './Dialog.svelte.ts';

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

const mockedGoto = vi.mocked(goto);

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
