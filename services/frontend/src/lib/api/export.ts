import type { IExportFileList, IResponse } from '$lib/types';
import { request } from './client';

export async function getExportFiles(): Promise<IResponse<IExportFileList>> {
	return await request('GET', 'api/export/files');
}
