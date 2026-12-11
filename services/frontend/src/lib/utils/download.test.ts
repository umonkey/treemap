import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { saveBlob } from './download';

const objectUrl = 'blob:test-object-url';

describe('saveBlob', () => {
	let createObjectURL: ReturnType<typeof vi.fn>;
	let revokeObjectURL: ReturnType<typeof vi.fn>;
	let click: ReturnType<typeof vi.spyOn>;

	beforeEach(() => {
		createObjectURL = vi.fn(() => objectUrl);
		revokeObjectURL = vi.fn();
		vi.stubGlobal('URL', { createObjectURL, revokeObjectURL });
		click = vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {});
	});

	afterEach(() => {
		vi.restoreAllMocks();
		vi.unstubAllGlobals();
	});

	it('saves the blob through a temporary anchor and revokes the object URL', () => {
		const blob = new Blob(['{"type":"FeatureCollection"}'], {
			type: 'application/geo+json'
		});
		const appendChild = vi.spyOn(document.body, 'appendChild');

		saveBlob(blob, 'trees.geojson');

		expect(createObjectURL).toHaveBeenCalledWith(blob);

		const anchor = appendChild.mock.calls[0][0] as HTMLAnchorElement;

		expect(anchor.tagName).toBe('A');
		expect(anchor.getAttribute('href')).toBe(objectUrl);
		expect(anchor.download).toBe('trees.geojson');
		expect(click).toHaveBeenCalledOnce();
		expect(click.mock.instances[0]).toBe(anchor);
		expect(document.body.contains(anchor)).toBe(false);
		expect(revokeObjectURL).toHaveBeenCalledWith(objectUrl);
	});
});
