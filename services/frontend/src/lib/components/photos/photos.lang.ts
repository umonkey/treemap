import { localize } from '$lib/locale';

interface StringList {
	takePhoto: () => string;
	pickFromGallery: () => string;
	addPhotos: () => string;
	addFromGallery: () => string;
	upload: () => string;
	categoryLabel: (category: string) => string;
	alertSubject: () => string;
}

class English implements StringList {
	protected readonly categories: Record<string, string> = {
		whole_tree: 'Whole tree',
		bark: 'Bark',
		leaf: 'Leaf',
		flower: 'Flower',
		fruit: 'Fruit',
		tree_pit: 'Tree pit',
		damage: 'Damage',
		stump: 'Stump',
		irrelevant: 'Irrelevant',
		other: 'Other'
	};

	takePhoto = () => 'Take a photo';
	pickFromGallery = () => 'Pick from gallery';
	addPhotos = () => 'Add photos';
	addFromGallery = () => 'Add from gallery';
	upload = () => 'Upload';
	categoryLabel = (category: string) => this.categories[category] ?? category;
	alertSubject = () => 'Alert';
}

class Russian extends English {
	protected override readonly categories: Record<string, string> = {
		whole_tree: 'Дерево целиком',
		bark: 'Кора',
		leaf: 'Лист',
		flower: 'Цветок',
		fruit: 'Плод',
		tree_pit: 'Приствольный круг',
		damage: 'Повреждение',
		stump: 'Пень',
		irrelevant: 'Не относится',
		other: 'Другое'
	};

	takePhoto = () => 'Сделать фото';
	pickFromGallery = () => 'Выбрать из галереи';
	addPhotos = () => 'Добавить фото';
	addFromGallery = () => 'Добавить из галереи';
	upload = () => 'Загрузить';
	alertSubject = () => 'Сигнал';
}

class Armenian extends English {
	protected override readonly categories: Record<string, string> = {
		whole_tree: 'Ամբողջ ծառը',
		bark: 'Կեղև',
		leaf: 'Տերև',
		flower: 'Ծաղիկ',
		fruit: 'Պտուղ',
		tree_pit: 'Բնափոս',
		damage: 'Վնասվածք',
		stump: 'Կոճղ',
		irrelevant: 'Անհամապատասխան',
		other: 'Այլ'
	};

	takePhoto = () => 'Լուսանկարել';
	pickFromGallery = () => 'Ընտրել պատկերասրահից';
	addPhotos = () => 'Ավելացնել լուսանկարներ';
	addFromGallery = () => 'Ավելացնել պատկերասրահից';
	upload = () => 'Վերբեռնել';
	alertSubject = () => 'Ահազանգ';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
