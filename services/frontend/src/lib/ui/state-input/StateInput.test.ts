import { fireEvent, render } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { locale } from '$lib/locale';
import StateInput from './StateInput.svelte';

describe('StateInput', () => {
	it('shows current value collapsed by default and expands/selects on click', async () => {
		const onChange = vi.fn();
		const { container } = render(StateInput, {
			props: {
				value: 'alive',
				onChange
			}
		});

		const trigger = container.querySelector('button.trigger') as HTMLButtonElement;
		expect(trigger).not.toBeNull();
		expect(trigger.getAttribute('aria-expanded')).toBe('false');
		expect(trigger.textContent?.trim()).toBe(locale.stateAlive());
		expect(container.querySelector('ul.options')).toBeNull();

		await fireEvent.click(trigger);

		expect(trigger.getAttribute('aria-expanded')).toBe('true');
		const options = container.querySelectorAll('ul.options button[role="option"]');
		expect(options.length).toBe(7);

		const deadOption = Array.from(options).find(
			(el) => el.textContent?.trim() === locale.stateDead()
		);
		expect(deadOption).toBeDefined();
		await fireEvent.click(deadOption!);

		expect(onChange).toHaveBeenCalledWith('dead');
		expect(trigger.getAttribute('aria-expanded')).toBe('false');
		expect(container.querySelector('ul.options')).toBeNull();
	});
});
