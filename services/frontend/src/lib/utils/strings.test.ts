import { userStore } from '$lib/stores/userStore.svelte';
import { describe, expect, it } from 'vitest';
import {
	fileAttribution,
	formatDate,
	formatDateShort,
	formatDateTime,
	shortenDisplayName
} from './strings';

describe('formatDate', () => {
	it('should format correctly', () => {
		expect(formatDate(1740304662)).toBe('23.02.2025');
	});
});

describe('formatDateShort', () => {
	it('should format correctly', () => {
		expect(formatDateShort(1740304662)).toBe('23.02.25');
	});
});

describe('formatDateTime', () => {
	it('should format correctly', () => {
		// 1740304662 is 2025-02-23 10:57:42 UTC
		// The test environment might be in a different timezone, so we'll check the format
		const result = formatDateTime(1740304662);
		expect(result).toMatch(/^\d{2}\.\d{2}\.\d{4} \d{2}:\d{2}$/);
	});
});

describe('fileAttribution', () => {
	it('should return an empty string on no data', () => {
		expect(
			fileAttribution({
				id: '1'
			})
		).toBe('');
	});

	it('should return an empty string on no user', () => {
		expect(
			fileAttribution({
				id: '1',
				added_at: 0,
				added_by: '12345'
			})
		).toBe('');
	});

	it('should return the correct attribution', () => {
		userStore.add([
			{
				id: '12345',
				name: 'Alice',
				picture: 'none.jpg',
				trees_count: 0,
				comments_count: 0,
				files_count: 0
			}
		]);

		expect(
			fileAttribution({
				id: '1',
				added_at: 1740304662,
				added_by: '12345'
			})
		).toBe('23.02.25 by Alice');
	});
});

describe('shortenDisplayName', () => {
	it('leaves single-word names untouched', () => {
		expect(shortenDisplayName('Cedrus')).toBe('Cedrus');
	});

	it('shortens two-word names to first name and initial', () => {
		expect(shortenDisplayName('Justin Forest')).toBe('Justin F.');
	});

	it('drops words after the second for longer names', () => {
		expect(shortenDisplayName('Justin Robert Forest')).toBe('Justin R.');
	});

	it('handles extra whitespace and empty names', () => {
		expect(shortenDisplayName('  Justin   Forest  ')).toBe('Justin F.');
		expect(shortenDisplayName('   ')).toBe('');
	});
});
