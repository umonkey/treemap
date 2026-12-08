import type { IHistoryList, IResponse, JournalEntityType } from '$lib/types';
import { request } from './client';

const buildJournalQuery = (cursor?: string | null, limit?: number): string => {
	const params = new URLSearchParams();

	if (cursor) {
		params.set('cursor', cursor);
	}

	if (limit !== undefined) {
		params.set('limit', limit.toString());
	}

	const query = params.toString();
	return query ? `?${query}` : '';
};

export async function getEntityJournal(
	entityType: JournalEntityType,
	entityId: string,
	cursor?: string | null,
	limit?: number
): Promise<IResponse<IHistoryList>> {
	const query = buildJournalQuery(cursor, limit);
	return await request<IHistoryList>('GET', `api/journal/${entityType}/${entityId}${query}`);
}

export async function getFieldJournal(
	entityType: JournalEntityType,
	entityId: string,
	fieldName: string,
	cursor?: string | null,
	limit?: number
): Promise<IResponse<IHistoryList>> {
	const query = buildJournalQuery(cursor, limit);
	return await request<IHistoryList>(
		'GET',
		`api/journal/${entityType}/${entityId}/${fieldName}${query}`
	);
}
