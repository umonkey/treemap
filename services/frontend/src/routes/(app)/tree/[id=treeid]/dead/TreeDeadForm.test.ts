import { goto } from '$app/navigation';
import { getFieldJournal } from '$lib/api/journal';
import { getTree, updateTreeState } from '$lib/api/trees';
import { DEFAULT_TREE } from '$lib/constants';
import { authStore } from '$lib/stores/authStore.svelte';
import type { IHistoryList, IResponse, ISingleTree, ITree } from '$lib/types';
import { cleanup, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, test, vi } from 'vitest';
import TreeDeadForm from './TreeDeadForm.svelte';

vi.mock('$app/navigation', async () => {
	return {
		goto: vi.fn()
	};
});

vi.mock('$lib/api/journal', () => ({
	getFieldJournal: vi.fn()
}));

vi.mock('$lib/api/trees', () => ({
	getTree: vi.fn(),
	updateTreeState: vi.fn()
}));

const mockedGoto = vi.mocked(goto);

describe('TreeDeadForm', async () => {
	afterEach(cleanup);

	test('handle form', async () => {
		const user = userEvent.setup();

		let saved = false;

		vi.mocked(getTree).mockImplementation(async (): Promise<IResponse<ISingleTree>> => {
			console.debug('GET');

			return {
				status: 200,
				data: {
					...DEFAULT_TREE,
					users: []
				}
			};
		});

		vi.mocked(updateTreeState).mockImplementation(
			async (id: string, state: string): Promise<IResponse<ITree>> => {
				expect(id).toBe('tree1');
				expect(state).toBe('dead');

				saved = true;

				return {
					status: 200,
					data: DEFAULT_TREE
				};
			}
		);

		authStore.set({
			token: 'secret',
			user: {
				id: 'user1',
				name: 'John Doe',
				picture: 'https://example.com/picture.jpg',
				email: 'john@example.com',
				trees_count: 0,
				comments_count: 0,
				files_count: 0,
				last_active_at: 0
			},
			roles: [],
			permissions: []
		});

		vi.mocked(getFieldJournal).mockImplementation(async (): Promise<IResponse<IHistoryList>> => {
			return {
				status: 200,
				data: {
					props: [],
					users: []
				}
			};
		});

		render(TreeDeadForm, {
			id: 'tree1'
		});

		const confirm = (
			await screen.findAllByRole('button', {
				name: /save/i
			})
		)[0];

		await user.click(confirm);

		expect(saved).toBe(true);
		expect(mockedGoto).toHaveBeenCalledWith('/tree/tree1/photos');
	});
});
