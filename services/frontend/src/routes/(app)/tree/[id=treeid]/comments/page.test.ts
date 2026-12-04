import { getComments } from '$lib/api/comments';
import CommentThread from '$lib/components/comments/CommentThread.svelte';
import { locale as appLocale } from '$lib/locale';
import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import Page from './+page.svelte';

vi.mock('$app/state', () => ({
	page: {
		params: { id: '42' }
	}
}));

vi.mock('$lib/api/comments', () => ({
	getComments: vi.fn()
}));

const mockedGetComments = vi.mocked(getComments);

describe('/tree/[id]/comments page', () => {
	beforeEach(() => {
		mockedGetComments.mockReset();
		mockedGetComments.mockResolvedValue({
			status: 200,
			data: { comments: [], users: [], trees: [] }
		});
	});

	afterEach(cleanup);

	it('renders "No problems reported." when there are no comments', async () => {
		render(Page);

		await waitFor(() => {
			expect(mockedGetComments).toHaveBeenCalledWith('tree', '42');
		});

		expect(screen.getByText('No problems reported.')).toBeTruthy();
	});

	it('defaults CommentThread to appLocale.noComments() when emptyMessage is omitted', async () => {
		render(CommentThread, {
			props: { entityType: 'panorama', entityId: '99' }
		});

		await waitFor(() => {
			expect(mockedGetComments).toHaveBeenCalledWith('panorama', '99');
		});

		expect(screen.getByText(appLocale.noComments())).toBeTruthy();
	});
});
