import { getRecentPhotos } from '$lib/api/photos';
import FALLBACK from '$lib/assets/tree.jpg';
import { locale as photosLocale } from '$lib/components/photos/photos.lang';
import { ViewerHashController } from '$lib/components/photos/viewerHash';
import { locale as appLocale } from '$lib/locale';
import { routes } from '$lib/routes';
import type {
	IGalleryItem,
	IPhotoFeed,
	IPhotoFeedAlert,
	ITree,
	ITreeFile,
	IUserRead,
	IWaterSource
} from '$lib/types';
import { formatDateShort } from '$lib/utils/strings';
import { formatSpecies } from '$lib/utils/trees';

const PAGE_SIZE = 24;

type Subject = {
	label: string;
	href: string;
};

export class PageState {
	slides = $state<IGalleryItem[]>([]);
	loading = $state<boolean>(false);
	error = $state<boolean>(false);
	cursor = $state<string | null>(null);
	hasMore = $state<boolean>(true);
	selected = $state<IGalleryItem | null>(null);

	#seenIds = new Set<string>();
	#users = new Map<string, IUserRead>();
	#trees = new Map<string, ITree>();
	#alerts = new Map<string, IPhotoFeedAlert>();
	#waterSources = new Map<string, IWaterSource>();
	#viewerHash = new ViewerHashController();

	load = async () => {
		if (this.loading || !this.hasMore) {
			return;
		}

		try {
			this.loading = true;
			const { status, data } = await getRecentPhotos({
				limit: PAGE_SIZE,
				cursor: this.cursor
			});

			if (status === 200 && data) {
				this.#addLookups(data);
				const added: IGalleryItem[] = [];

				for (const file of data.files) {
					if (this.#seenIds.has(file.id)) {
						continue;
					}
					this.#seenIds.add(file.id);
					added.push(this.#formatSlide(file));
				}

				this.slides = [...this.slides, ...added];
				this.#syncFromHash();
				this.error = false;
				this.cursor = data.next_cursor ?? null;
				this.hasMore = Boolean(data.next_cursor);
			} else {
				this.error = true;
			}
		} catch (err) {
			console.error('Failed to load recent photos:', err);
			this.error = true;
		} finally {
			this.loading = false;
		}
	};

	reset = () => {
		this.#seenIds.clear();
		this.#users.clear();
		this.#trees.clear();
		this.#alerts.clear();
		this.#waterSources.clear();
		this.slides = [];
		this.cursor = null;
		this.hasMore = true;
		this.error = false;
	};

	handleLoadMore = () => {
		if (this.loading || !this.hasMore) {
			return;
		}
		this.load();
	};

	openViewer = (item: IGalleryItem) => {
		this.selected = item;
		this.#viewerHash.open(item.id);
	};

	selectViewer = (item: IGalleryItem) => {
		this.selected = item;
		this.#viewerHash.select(item.id);
	};

	closeViewer = () => {
		this.selected = null;
		this.#viewerHash.close();
	};

	watchHash = () => this.#viewerHash.watch(this.#applyHashId);

	#addLookups = (data: IPhotoFeed) => {
		for (const user of data.users) {
			this.#users.set(user.id, user);
		}
		for (const tree of data.trees) {
			this.#trees.set(tree.id, tree);
		}
		for (const alert of data.alerts) {
			this.#alerts.set(alert.id, alert);
		}
		for (const source of data.water_sources) {
			this.#waterSources.set(source.id, source);
		}
	};

	#formatSlide = (file: ITreeFile): IGalleryItem => {
		const dateLabel = file.added_at ? formatDateShort(file.added_at) : '';
		const user = file.added_by ? this.#users.get(file.added_by) : undefined;
		const subject = this.#subject(file);

		return {
			id: file.id,
			small: file.urls?.small ?? FALLBACK,
			large: file.urls?.large ?? file.urls?.small ?? FALLBACK,
			label: file.ai_category ? photosLocale.categoryLabel(file.ai_category) : '',
			description: dateLabel,
			...(user && file.added_by && file.added_at
				? {
						authorId: file.added_by,
						authorName: user.name,
						dateLabel
					}
				: {}),
			...(subject ? { subjectLabel: subject.label, subjectHref: subject.href } : {})
		};
	};

	#subject = (file: ITreeFile): Subject | undefined => {
		if (!file.entity_type || !file.entity_id) {
			return undefined;
		}

		if (file.entity_type === 'tree') {
			const tree = this.#trees.get(file.entity_id);

			if (!tree) {
				return undefined;
			}

			const species = formatSpecies(tree.species);

			return {
				label: tree.address ? `${species} on ${tree.address}` : species,
				href: routes.treeDetails(tree.id)
			};
		}

		if (file.entity_type === 'alert') {
			const alert = this.#alerts.get(file.entity_id);

			if (!alert) {
				return undefined;
			}

			return {
				label: alert.description?.trim() || photosLocale.alertSubject(),
				href: routes.alertDetails(alert.id)
			};
		}

		const source = this.#waterSources.get(file.entity_id);

		if (!source) {
			return undefined;
		}

		return {
			label: appLocale.waterTitle(),
			href: routes.waterDetails(source.id)
		};
	};

	#applyHashId = (id: string | null) => {
		this.selected = id ? (this.slides.find((s) => s.id === id) ?? null) : null;
	};

	#syncFromHash = () => {
		const id = this.#viewerHash.readId();
		if (id) {
			this.#applyHashId(id);
		}
	};
}
