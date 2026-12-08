import { showInfo } from '$lib/errors';
import { locale } from '$lib/locale';
import type { IWaterSource } from '$lib/types';

export class WaterSheetState {
	public copyCoordinates = async (source: IWaterSource) => {
		const coordinates = `${source.lat.toFixed(6)}, ${source.lon.toFixed(6)}`;

		try {
			await navigator.clipboard.writeText(coordinates);
			showInfo(locale.copiedToClipboard());
		} catch (e) {
			console.error('Failed to copy water coordinates to clipboard', e);
		}
	};

	public copyId = async (id: string) => {
		try {
			await navigator.clipboard.writeText(id);
			showInfo(locale.copiedToClipboard());
		} catch (e) {
			console.error('Failed to copy water id to clipboard', e);
		}
	};
}
