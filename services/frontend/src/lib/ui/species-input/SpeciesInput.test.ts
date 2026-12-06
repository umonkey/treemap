import { cleanup, render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vitest';
import SpeciesInput from './SpeciesInput.svelte';

beforeEach(() => {
	const mockFetch = vi.fn();

	mockFetch.mockImplementation(async (req) => {
		// Simulate history.
		if (req.url === 'https://api.treemaps.app/api/species/suggest') {
			return {
				ok: true,
				status: 200,
				json: async () => ({ species: ['Ulmus', 'Elm', 'unknown'] })
			};
		}

		// Simulate search suggestions.
		if (req.url.startsWith('https://api.treemaps.app/api/species/search?')) {
			return {
				ok: true,
				status: 200,
				json: async () => ({
					species: [
						{
							name: 'Ulmus',
							local: 'Elm'
						}
					]
				})
			};
		}

		console.warn(`[test] Failing an unexpected fetch call: ${req.url}`);

		throw new Error(`Unexpected fetch call: ${req.url}`);
	});

	vi.stubGlobal('fetch', mockFetch);
});

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('SpeciesInput', async () => {
	afterEach(cleanup);

	test('handle input', async () => {
		const user = userEvent.setup();

		let value = '';

		render(SpeciesInput, {
			value,
			onChange: (v: string) => {
				value = v;
			}
		});

		const input = screen.getByRole('textbox');
		await user.type(input, 'ulmus');
		await user.tab();

		expect(value).toBe('ulmus');
	});

	test('show suggestions', async () => {
		const user = userEvent.setup();

		let value = '';

		render(SpeciesInput, {
			value,
			onChange: (v: string) => {
				value = v;
			}
		});

		const input = screen.getByRole('textbox');
		await user.type(input, 'ulm');
		// await user.tab();

		const list = screen.getByRole('list', {
			name: /suggestions/i
		});

		const items = within(list).getAllByRole('listitem');
		const names = items.map((item) => item.textContent);
		expect(names).toStrictEqual(['Ulmus ~ Elm']);
	});

	test('hide "Unknown" and "Unknown tree" values', async () => {
		const { rerender } = render(SpeciesInput, {
			value: 'Unknown',
			onChange: () => {}
		});

		const input = screen.getByRole('textbox') as HTMLInputElement;
		expect(input.value).toBe('');

		await rerender({ value: 'Unknown tree' });
		expect(input.value).toBe('');

		await rerender({ value: 'Ulmus' });
		expect(input.value).toBe('Ulmus');
	});

	test('recent species hidden by default and toggled by clock button', async () => {
		const user = userEvent.setup();
		let value = '';

		render(SpeciesInput, {
			value,
			onChange: (v: string) => {
				value = v;
			}
		});

		expect(screen.queryByRole('listbox')).toBeNull();

		const clockButton = await screen.findByRole('button', { name: /recent species/i });
		const input = screen.getByRole('textbox') as HTMLInputElement;
		expect(input.readOnly).toBe(false);

		await user.click(clockButton);

		expect(input.readOnly).toBe(true);
		const listbox = screen.getByRole('listbox', { name: /recent species/i });
		const options = within(listbox).getAllByRole('option');
		expect(options.map((o) => o.textContent?.trim())).toStrictEqual(['Ulmus', 'Elm', 'unknown']);

		await user.click(options[1]);

		expect(value).toBe('Elm');
		expect(input.value).toBe('Elm');
		expect(input.readOnly).toBe(false);
		expect(screen.queryByRole('listbox')).toBeNull();
	});

	test('recent species closes on click outside and escape', async () => {
		const user = userEvent.setup();

		render(SpeciesInput, {
			value: '',
			onChange: () => {}
		});

		const clockButton = await screen.findByRole('button', { name: /recent species/i });
		const input = screen.getByRole('textbox') as HTMLInputElement;

		// Close on click outside
		await user.click(clockButton);
		expect(screen.getByRole('listbox')).toBeTruthy();
		expect(input.readOnly).toBe(true);

		await user.click(document.body);
		expect(screen.queryByRole('listbox')).toBeNull();
		expect(input.readOnly).toBe(false);

		// Close on Escape
		await user.click(clockButton);
		expect(screen.getByRole('listbox')).toBeTruthy();
		expect(input.readOnly).toBe(true);

		await user.keyboard('{Escape}');
		expect(screen.queryByRole('listbox')).toBeNull();
		expect(input.readOnly).toBe(false);
	});

	test('clock button hidden when nosuggestions is true', () => {
		render(SpeciesInput, {
			value: '',
			nosuggestions: true,
			onChange: () => {}
		});

		expect(screen.queryByRole('button', { name: /recent species/i })).toBeNull();
	});
});
