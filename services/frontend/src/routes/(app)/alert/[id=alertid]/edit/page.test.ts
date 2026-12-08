import { goto } from '$app/navigation';
import { updateAlert, type IAlert } from '$lib/api/alerts';
import { mapBus } from '$lib/buses/mapBus';
import { routes } from '$lib/routes';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import { ALERT_CONTEXT_KEY, AlertLayoutState } from '../layout.svelte.ts';
import Page from './+page.svelte';

vi.mock('$app/state', () => ({
	page: {
		params: { id: '1' }
	}
}));

vi.mock('$app/navigation', () => ({
	goto: vi.fn()
}));

vi.mock('$lib/api/alerts', () => ({
	getAlert: vi.fn(),
	updateAlert: vi.fn()
}));

const mockedGoto = vi.mocked(goto);
const mockedUpdateAlert = vi.mocked(updateAlert);

const makeAlert = (overrides: Partial<IAlert> = {}): IAlert => ({
	id: '1',
	lat: 40.1,
	lon: 44.5,
	created_at: 1,
	description: 'Original text',
	source: 'web',
	editable: true,
	photo_count: 0,
	comment_count: 0,
	...overrides
});

const renderWithLayout = (alert: IAlert) => {
	const layoutState = new AlertLayoutState();
	layoutState.id = alert.id;
	layoutState.alert = alert;
	const applyUpdateSpy = vi.spyOn(layoutState, 'applyUpdate');

	render(Page, {
		context: new Map([[ALERT_CONTEXT_KEY, layoutState]])
	});

	return { layoutState, applyUpdateSpy };
};

let emitSpy: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
	mockedGoto.mockClear();
	mockedUpdateAlert.mockReset();
	emitSpy = vi.spyOn(mapBus, 'emit');
});

afterEach(() => {
	cleanup();
	emitSpy.mockRestore();
});

describe('edit alert page', () => {
	test('prefills the textarea with the alert description', async () => {
		renderWithLayout(makeAlert());

		const textarea = (await screen.findByLabelText('Description')) as HTMLTextAreaElement;
		expect(textarea.value).toBe('Original text');
	});

	test('trims the description, saves it, updates layout, and opens alert details', async () => {
		const user = userEvent.setup();
		const updated = makeAlert({ description: 'trimmed text' });

		mockedUpdateAlert.mockResolvedValueOnce({
			status: 200,
			data: updated,
			error: undefined
		});

		const { applyUpdateSpy } = renderWithLayout(makeAlert());

		const textarea = (await screen.findByLabelText('Description')) as HTMLTextAreaElement;
		await user.clear(textarea);
		await user.type(textarea, '  trimmed text  ');

		const save = screen.getByRole('button', { name: 'Save' }) as HTMLButtonElement;
		await waitFor(() => expect(save.disabled).toBe(false));

		await user.click(save);

		await waitFor(() =>
			expect(mockedUpdateAlert).toHaveBeenCalledWith('1', { description: 'trimmed text' })
		);
		expect(applyUpdateSpy).toHaveBeenCalledWith(updated);
		expect(mockedGoto).toHaveBeenCalledWith(routes.alertDetails('1'));
		expect(mapBus.emit).toHaveBeenCalledWith('reload');
	});

	test('saves when Ctrl+Enter is pressed in the description', async () => {
		const user = userEvent.setup();
		const updated = makeAlert({ description: 'updated text' });

		mockedUpdateAlert.mockResolvedValueOnce({
			status: 200,
			data: updated,
			error: undefined
		});

		const { applyUpdateSpy } = renderWithLayout(makeAlert());

		const textarea = (await screen.findByLabelText('Description')) as HTMLTextAreaElement;
		await user.clear(textarea);
		await user.type(textarea, 'updated text');

		await fireEvent.keyDown(textarea, { key: 'Enter', ctrlKey: true });

		await waitFor(() =>
			expect(mockedUpdateAlert).toHaveBeenCalledWith('1', { description: 'updated text' })
		);
		expect(applyUpdateSpy).toHaveBeenCalledWith(updated);
		expect(mockedGoto).toHaveBeenCalledWith(routes.alertDetails('1'));
	});

	test('navigates back to alert details when Cancel is clicked', async () => {
		const user = userEvent.setup();
		renderWithLayout(makeAlert());

		const cancel = screen.getByRole('button', { name: 'Cancel' });
		await user.click(cancel);

		expect(mockedGoto).toHaveBeenCalledWith(routes.alertDetails('1'));
	});

	test('shows an error and keeps Save disabled for a non-editable alert', async () => {
		renderWithLayout(makeAlert({ editable: false }));

		expect(await screen.findByText('You are not allowed to edit this alert.')).toBeTruthy();

		const save = screen.getByRole('button', { name: 'Save' }) as HTMLButtonElement;
		expect(save.disabled).toBe(true);
	});
});
