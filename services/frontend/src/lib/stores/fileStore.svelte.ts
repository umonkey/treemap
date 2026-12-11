class FileStore {
	files = $state<File[]>([]);
	uploading = $state(false);
	progress = $state(0);
	message = $state<string | null>(null);

	reset = () => {
		this.files = [];
		this.uploading = false;
		this.progress = 0;
		this.message = null;
	};
}

export const fileStore = new FileStore();
