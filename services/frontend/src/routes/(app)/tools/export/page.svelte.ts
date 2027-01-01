import { getExportFiles } from '$lib/api/export';
import type { IError, IExportFile } from '$lib/types';

export class ExportPage {
	loading = $state<boolean>(true);
	data = $state<IExportFile[]>([]);
	error = $state<IError | undefined>(undefined);

	reload = async () => {
		try {
			this.loading = true;

			const { status, data, error: err } = await getExportFiles();

			if (status === 200 && data) {
				this.data = data.files;
				this.error = undefined;
			} else {
				this.data = [];
				this.error = err;
			}
		} finally {
			this.loading = false;
		}
	};
}
