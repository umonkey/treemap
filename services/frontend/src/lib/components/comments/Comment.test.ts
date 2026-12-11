import { locale } from '$lib/locale';
import { routes } from '$lib/routes';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IComment, IUser } from '$lib/types';
import { cleanup, render } from '@testing-library/svelte';
import { afterEach, describe, expect, test } from 'vitest';
import Comment from './Comment.svelte';

const comment = (overrides: Partial<IComment> = {}): IComment => ({
	id: '1',
	entity_type: 'tree',
	entity_id: '10',
	added_at: 0,
	added_by: 'user1',
	message: 'Hello',
	...overrides
});

const user = (overrides: Partial<IUser> = {}): IUser => ({
	id: 'user1',
	name: 'Alice',
	email: 'alice@example.com',
	picture: '',
	trees_count: 1,
	comments_count: 2,
	files_count: 4,
	last_active_at: 0,
	...overrides
});

describe('Comment', () => {
	afterEach(cleanup);

	test('renders the system label when the comment has no author', () => {
		const { container } = render(Comment, {
			props: { comment: comment({ added_by: null }) }
		});

		expect(container.textContent).toContain(locale.commentSystem());
	});

	test('renders an author link when added_by is set and user is unknown', () => {
		const { container } = render(Comment, {
			props: { comment: comment({ added_by: 'missing-user' }) }
		});

		const link = container.querySelector('a.author-link');
		expect(link?.getAttribute('href')).toBe(routes.userDetails('missing-user'));
		expect(link?.textContent?.trim()).toBe(locale.userUnknown());
	});

	test('renders an author link with user name when user is loaded', () => {
		userStore.add([user({ id: 'user1', name: 'Alice' })]);

		const { container } = render(Comment, {
			props: { comment: comment({ added_by: 'user1' }) }
		});

		const link = container.querySelector('a.author-link');
		expect(link?.getAttribute('href')).toBe(routes.userDetails('user1'));
		expect(link?.textContent?.trim()).toBe('Alice');
	});

	test('renders a plain-styled tree link when showEntityLink is true', () => {
		const { container } = render(Comment, {
			props: { comment: comment({ entity_id: '42', added_by: 'user1' }), showEntityLink: true }
		});

		const entityLink = container.querySelector('a.entity-link');
		expect(entityLink?.getAttribute('href')).toBe(routes.treeDetails('42'));
		expect(entityLink?.textContent?.trim()).toBe('42');
		expect(container.querySelector('a.author-link')).toBeNull();
	});

	test('links a water comment to the water details page', () => {
		const { container } = render(Comment, {
			props: {
				comment: comment({ entity_type: 'water', entity_id: '7' }),
				showEntityLink: true
			}
		});

		const entityLink = container.querySelector('a.entity-link');
		expect(entityLink?.getAttribute('href')).toBe(routes.waterDetails('7'));
		expect(entityLink?.textContent?.trim()).toBe('7');
	});

	test('renders the entity id as text for an unknown entity type', () => {
		const { container } = render(Comment, {
			props: {
				comment: comment({ entity_type: 'alert', entity_id: '9' }),
				showEntityLink: true
			}
		});

		expect(container.querySelector('a.entity-link')).toBeNull();
		expect(container.textContent).toContain('9');
	});
});
