import { describe, expect, it } from 'vitest';
import { activeUserTab, userTabs } from './UserTabs.svelte.ts';

describe('userTabs', () => {
	it('returns the tab definitions in display order', () => {
		expect(userTabs('1').map((tab) => tab.id)).toEqual([
			'preview',
			'photos',
			'comments',
			'history'
		]);
	});

	it('omits the photos tab when the user cannot read photos', () => {
		expect(userTabs('1', false).map((tab) => tab.id)).toEqual(['preview', 'comments', 'history']);
	});
});

describe('activeUserTab', () => {
	it('finds the preview tab on the user root URL', () => {
		expect(activeUserTab('/user/1', '1')?.id).toBe('preview');
	});

	it('finds the photos tab', () => {
		expect(activeUserTab('/user/1/photos', '1')?.id).toBe('photos');
	});

	it('finds the comments tab', () => {
		expect(activeUserTab('/user/1/comments', '1')?.id).toBe('comments');
	});

	it('finds the history tab', () => {
		expect(activeUserTab('/user/1/history', '1')?.id).toBe('history');
	});

	it('returns undefined when the pathname belongs to another user', () => {
		expect(activeUserTab('/user/2/photos', '1')).toBeUndefined();
	});

	it('returns undefined for the photos tab when the user cannot read photos', () => {
		expect(activeUserTab('/user/1/photos', '1', false)).toBeUndefined();
	});
});
