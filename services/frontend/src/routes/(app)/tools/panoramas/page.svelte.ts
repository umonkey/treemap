import { getPanoramas, updatePanorama, type Panorama } from '$lib/api/panoramas';
import type { IError } from '$lib/types';
import { showError } from '$lib/errors';
import { onPageFocus } from '$lib/utils/onPageFocus';
import { formatDate } from '$lib/utils/strings';

const statusLabels: Record<string, string> = {
	NEEDS_FILES: 'needs files',
	NEEDS_PROCESSING: 'processing',
	NEEDS_PROCESSING_FINISH: 'processing',
	NEEDS_CLEAN_RESTART: 'clean restart',
	SUCCESS: 'ready',
	FAILURE: 'failure'
};

export function getStatusLabel(status: string): string {
	return statusLabels[status] ?? status.toLowerCase().replaceAll('_', ' ');
}

export class PageState {
	panoramas = $state<Panorama[]>([]);
	query = $state<string>('');
	isLoading = $state<boolean>(false);
	error = $state<IError | undefined>(undefined);

	filteredPanoramas = $derived.by(() => {
		const q = this.query.trim().toLowerCase();

		if (!q) {
			return this.panoramas;
		}

		return this.panoramas.filter(
			(pano) =>
				formatDate(pano.created_at).toLowerCase().includes(q) ||
				pano.title.toLowerCase().includes(q) ||
				getStatusLabel(pano.status).toLowerCase().includes(q)
		);
	});

	reload = async (options?: { silent?: boolean }) => {
		if (!options?.silent) {
			this.isLoading = true;
		}
		this.error = undefined;
		const res = await getPanoramas();
		if (!options?.silent) {
			this.isLoading = false;
		}
		if (res.status === 200 && res.data) {
			this.panoramas = res.data.panoramas;
		} else {
			this.error = res.error;
		}
	};

	updateVisibility = async (id: string, visible: boolean) => {
		const res = await updatePanorama(id, { visible });
		if (res.status === 200 && res.data) {
			const index = this.panoramas.findIndex((p) => p.id === id);
			if (index !== -1) {
				this.panoramas[index].visible = visible;
			}
		} else {
			showError(res.error?.description || 'Failed to update visibility');
			await this.reload();
		}
	};

	public setup = () => {
		return onPageFocus(() => {
			if (!this.isLoading) {
				this.reload({ silent: true });
			}
		});
	};
}
