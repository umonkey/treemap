export type { IError, IResponse } from './types_response';

export interface ILatLng {
	lat: number;
	lng: number;
}

export interface IBounds {
	n: number;
	e: number;
	s: number;
	w: number;
	zoom?: number;
}

export type MountFn = (fn: () => void) => void;
export type DestroyFn = (fn: () => void) => void;

export interface ITreeFile {
	id: string;
	added_at?: number;
	added_by?: string;
	entity_type?: 'tree' | 'water' | 'alert' | null;
	entity_id?: string | null;
	urls?: {
		original?: string | null;
		large?: string | null;
		small?: string | null;
	};
	kind?: string;
	width?: number | null;
	height?: number | null;
	ai_category?: string | null;
}

export interface ITreeTag {
	key: string;
	value: string;
}

export interface IUserRead {
	id: string;
	name: string;
	picture: string;
	trees_count: number;
	comments_count: number;
	files_count: number;
}

export interface IUser extends IUserRead {
	email: string;
	last_active_at?: number;
}

export interface IMeRead {
	user: IUserRead;
	email: string;
	roles: string[];
	permissions: string[];
}

export interface IAdminUserRead extends IUserRead {
	email: string;
	roles: string[];
	permissions: string[];
}

export interface IAdminUserList {
	users: IAdminUserRead[];
}

export interface IAdminUserCreate {
	email: string;
	name?: string | null;
	role?: string;
}

export interface IAdminUserUpdate {
	name?: string;
	picture?: string;
}

export interface ITopUser {
	id: string;
	name: string;
	picture: string;
	count: number;
}

export interface ITopUserList {
	users: ITopUser[];
}

export interface ILoginResponse {
	token: string;
	user: IUser;
	roles: string[];
	permissions: string[];
}

export interface ITree {
	id: string;
	lat: number;
	lon: number;
	address: string | null;
	species: string;
	notes: string | null;
	height: number | null;
	circumference: number | null;
	diameter: number | null;
	state: string;
	added_at: number;
	updated_at: number;
	added_by: string;
	year: number | null;
	replaces: string | null;
	replaced_by: string | null;
	thumbnail_url?: string | null;
	files: ITreeFile[];
}

export interface ISingleTree extends ITree {
	users: IUserRead[];
	comment_count?: number;
	tags?: ITreeTag[];
}

export interface IMarkers {
	trees: ITree[];
}

export interface IWaterSource {
	id: string;
	lat: number;
	lon: number;
	status: string;
	created_at: number;
	created_by: string;
	updated_at: number;
	files?: ITreeFile[];
	users?: IUserRead[];
	comment_count?: number;
}

export interface IWaterUpdatePayload {
	lat?: number | null;
	lon?: number | null;
	status?: string | null;
	files?: string[];
}

export interface IHistoryChange {
	id: string;
	added_at: number;
	added_by: string;
	name: string;
	value: string;
}

export interface IHistoryList {
	props: IHistoryChange[];
	users: IUserRead[];
	next_cursor?: string | null;
}

export interface IStats {
	count: number;
}

export interface ITreeUpdatePayload {
	lat?: number | null;
	lon?: number | null;
	address?: string | null;
	species?: string | null;
	notes?: string | null;
	height?: number | null;
	circumference?: number | null;
	diameter?: number | null;
	state?: string | null;
	year?: number | null;
}

export interface ISpecies {
	name: string;
	local: string;
}

export interface ISpeciesDetails {
	name: string;
	local: string;
	keywords: string[];
	wikidata_id: string;
}

export interface ISpeciesListItem extends ISpeciesDetails {
	count: number;
}

export interface ISpeciesSuggestList {
	species: string[];
}

export interface ISpeciesSearchList {
	species: ISpecies[];
}

export interface ISpeciesList {
	species: ISpeciesListItem[];
}

export interface IStreet {
	name: string;
}

export interface IStreetList {
	streets: IStreet[];
}

export type CommentEntityType = 'tree' | 'water' | 'panorama' | 'alert';

export interface IComment {
	id: string;
	entity_type: string;
	entity_id: string;
	added_at: number;
	added_by: string | null;
	message: string;
}

export interface ICommentList {
	comments: IComment[];
	users: IUserRead[];
	trees: ITree[];
	next_cursor?: string | null;
}

export interface IUserFileList {
	files: ITreeFile[];
	next_cursor?: string | null;
}

/** The alert fields the recent-photos feed needs to caption a photo. */
export interface IPhotoFeedAlert {
	id: string;
	description: string | null;
}

export interface IPhotoFeed {
	files: ITreeFile[];
	users: IUserRead[];
	trees: ITree[];
	alerts: IPhotoFeedAlert[];
	water_sources: IWaterSource[];
	next_cursor?: string | null;
}

export type JournalEntityType = 'tree' | 'water_source' | 'panorama' | 'user' | 'alert';

export interface IUserHistoryChange {
	id: string;
	entity_type: string;
	entity_id: string;
	added_at: number;
	name: string;
	value: string;
}

export interface IUserHistoryList {
	props: IUserHistoryChange[];
	next_cursor?: string | null;
}

export interface ILatLon {
	lat: number;
	lon: number;
}

export interface IAddTreesRequest {
	points: ILatLon[];
	species: string;
	notes: string | null;
	height: number | null;
	circumference: number | null;
	diameter: number | null;
	year: number | null;
	state: string | null;
	files: string[];
}

export interface IReplaceTreeRequest {
	species: string;
	notes: string | null;
	height?: number | null;
	circumference?: number | null;
	diameter?: number | null;
	year: number | null;
	state: string | null;
	files: string[];
}

export interface ITreeList {
	trees: ITree[];
	users: IUserRead[];
	next_cursor?: string | null;
}

export interface ISpeciesStats {
	name: string;
	count: number;
	subspecies: {
		name: string;
		count: number;
	}[];
}

export interface IStreetStats {
	address: string;
	count: number;
}

export interface IStateStats {
	state: string;
	count: number;
}

export interface ISpeciesStatsList {
	stats: ISpeciesStats[];
}

export interface IStreetStatsList {
	stats: IStreetStats[];
}

export interface IStateStatsList {
	stats: IStateStats[];
}

export interface IMyPosition {
	lat: number;
	lng: number;
	accuracy: number;
}

export type LikeEntityType = 'tree' | 'user' | 'water' | 'alert';

export interface ILike {
	entity_type: LikeEntityType;
	entity_id: string;
	user_id: string;
}

/**
 * This is the raw error object that we receive from the API.
 */
export interface IRawError {
	error: {
		code: string;
		description: string;
	};
}

export interface IGalleryItem {
	id: string;
	small: string;
	large: string;
	label: string;
	description: string;
	authorId?: string;
	authorName?: string;
	dateLabel?: string;
	subjectLabel?: string;
	subjectHref?: string;
}

export interface IHeatMap {
	date: string;
	value: number;
}

export interface IHeatMapList {
	heatmap: IHeatMap[];
}

/**
 * Ticket for file upload.
 */
export interface IUploadTicket {
	id: string;
	url: string;
}

/**
 * Result of a voice recording transcription and the changes it applied.
 */
export interface ITranscriptionResult {
	id: string;
	understood: boolean;
	text: string;
	applied: string[];
	warnings: string[];
}

export interface IExportFile {
	name: string;
	url: string;
	size: number;
}

export interface IExportFileList {
	files: IExportFile[];
}

export type DuplicateList = {
	duplicates: {
		from_id: string;
		to_id: string;
	}[];
};

export interface IObservation {
	id: string;
	tree_id: string;
	created_at: number;
	created_by: string;
	bark_damage: boolean;
	dry_branches: boolean;
	leaking: boolean;
	root_damage: boolean;
	open_roots: boolean;
	bug_holes: boolean;
	topping: boolean;
	fungal_bodies: boolean;
	vfork: boolean;
	cavities: boolean;
	vines: boolean;
	nests: boolean;
	nesting_boxes: boolean;
	inclined: boolean;
}

export interface IMcpToken {
	id: string;
	name: string;
	hint: string;
	created_at: number;
	last_used_at: number | null;
	request_count: number;
	expired: boolean;
}

export interface IMcpTokenList {
	tokens: IMcpToken[];
}

export interface IMcpTokenCreated {
	id: string;
	name: string;
	hint: string;
	token: string;
	created_at: number;
}

export type StreetReport = {
	street: string;
	total: number;
	existing: number;
	total_shade: number;
	average_shade: number;

	states: {
		state: string;
		count: number;
	}[];

	heights: {
		value: number;
		count: number;
	}[];

	crowns: {
		value: number;
		count: number;
	}[];

	girths: {
		value: number;
		count: number;
	}[];

	species: {
		species: string;
		count: number;
		height: number;
		diameter: number;
		girth: number;
	}[];
};
