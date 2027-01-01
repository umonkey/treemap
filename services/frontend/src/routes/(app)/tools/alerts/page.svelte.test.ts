import { getAlertList, type IAlertRecord } from '$lib/api/alerts';
import { userStore } from '$lib/stores/userStore.svelte';
import type { IUser } from '$lib/types';
import { formatDate } from '$lib/utils/strings';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { PageState } from './page.svelte';

vi.mock('$lib/api/alerts', () => ({
	getAlertList: vi.fn()
}));

const mockedGetAlertList = vi.mocked(getAlertList);

const user: IUser = {
	id: '42',
	name: 'Alice',
	email: 'alice@example.com',
	picture: '',
	trees_count: 0,
	comments_count: 0,
	files_count: 0,
	last_active_at: 0
};

const webAlert: IAlertRecord = {
	id: '7',
	created_at: 1740304662,
	created_by: '42',
	source: 'web',
	username: null,
	language_code: null,
	lat: 40.1,
	lon: 44.5,
	description: 'A broken branch',
	status: 'draft',
	response_text: null,
	responded_at: null,
	reported_at: null,
	ping_at: null
};

const telegramAlert: IAlertRecord = {
	...webAlert,
	id: '8',
	source: 'telegram',
	created_by: '42',
	username: 'alice_tg'
};

describe('alerts list PageState', () => {
	beforeEach(() => {
		userStore.clear();
		mockedGetAlertList.mockReset();
	});

	it('loads alerts and users', async () => {
		mockedGetAlertList.mockResolvedValueOnce({
			status: 200,
			data: { alerts: [webAlert], users: [user] }
		});

		const state = new PageState();

		await state.reload();

		expect(state.alerts).toEqual([webAlert]);
		expect(userStore.get(user.id)).toEqual(user);
		expect(state.error).toBeUndefined();
	});

	it('resolves a web reporter by id', () => {
		const state = new PageState();
		userStore.add([user]);

		expect(state.reporter(webAlert)).toEqual(user);
	});

	it('never matches a Telegram id against platform users', () => {
		const state = new PageState();
		userStore.add([user]);

		expect(state.reporter(telegramAlert)).toBeUndefined();
	});

	it('returns all alerts when the query is empty', () => {
		const state = new PageState();
		state.alerts = [webAlert, telegramAlert];

		expect(state.filteredAlerts).toEqual([webAlert, telegramAlert]);
	});

	it('filters alerts by formatted date, ignoring case and surrounding whitespace', () => {
		const state = new PageState();
		state.alerts = [webAlert, telegramAlert];
		state.query = `  ${formatDate(webAlert.created_at).toUpperCase()}  `;

		expect(state.filteredAlerts).toEqual([webAlert, telegramAlert]);
	});

	it('filters web alerts by reporter name', () => {
		const state = new PageState();
		userStore.add([{ ...user, name: 'Alice Adams' }]);
		state.alerts = [webAlert, telegramAlert];
		state.query = 'alice adams';

		expect(state.filteredAlerts).toEqual([webAlert]);
	});

	it('filters web alerts by shortened reporter name', () => {
		const state = new PageState();
		userStore.add([{ ...user, name: 'Alice Adams' }]);
		state.alerts = [webAlert, telegramAlert];
		state.query = 'alice a.';

		expect(state.filteredAlerts).toEqual([webAlert]);
	});

	it('filters Telegram alerts by username', () => {
		const state = new PageState();
		userStore.add([user]);
		state.alerts = [webAlert, telegramAlert];
		state.query = '@alice_tg';

		expect(state.filteredAlerts).toEqual([telegramAlert]);
	});

	it('filters alerts by description', () => {
		const state = new PageState();
		state.alerts = [webAlert, telegramAlert];
		state.query = 'BROKEN';

		expect(state.filteredAlerts).toEqual([webAlert, telegramAlert]);
	});

	it('returns no alerts when nothing matches the query', () => {
		const state = new PageState();
		state.alerts = [webAlert, telegramAlert];
		state.query = 'nothing matches';

		expect(state.filteredAlerts).toEqual([]);
	});

	it('stores the API error when loading fails', async () => {
		mockedGetAlertList.mockResolvedValueOnce({
			status: 403,
			error: { code: 'Forbidden', description: 'Missing alert:manage.' }
		});

		const state = new PageState();

		await state.reload();

		expect(state.error).toEqual({ code: 'Forbidden', description: 'Missing alert:manage.' });
		expect(state.alerts).toEqual([]);
	});
});
