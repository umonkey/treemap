import { getRecentPhotos } from '$lib/api/photos';
import FALLBACK from '$lib/assets/tree.jpg';
import { locale as photosLocale } from '$lib/components/photos/photos.lang';
import { ViewerHashController } from '$lib/components/photos/viewerHash';
import type { IGalleryItem, ITreeFile } from '$lib/types';
import { formatDateShort } from '$lib/utils/strings';

const PAGE_SIZE = 24;

const formatSlide = (file: ITreeFile): IGalleryItem => ({
	id: file.id,
	small: file.urls?.small ?? FALLBACK,
	large: file.urls?.large ?? file.urls?.small ?? FALLBACK,
	label: file.ai_category ? photosLocale.categoryLabel(file.ai_category) : '',
	description: file.added_at ? formatDateShort(file.added_at) : ''
});

export class PageState {
	slides = $state<IGalleryItem[]>([]);
	loading = $state<boolean>(false);
	error = $state<boolean>(false);
	cursor = $state<string | null>(null);
	hasMore = $state<boolean>(true);
	selected = $state<IGalleryItem | null>(null);

	#seenIds = new Set<string>();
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
				const added: IGalleryItem[] = [];

				for (const file of data.files) {
					if (this.#seenIds.has(file.id)) {
						continue;
					}
					this.#seenIds.add(file.id);
					added.push(formatSlide(file));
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
