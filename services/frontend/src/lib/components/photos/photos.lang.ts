import { localize } from '$lib/locale';

interface StringList {
	takePhoto: () => string;
	pickFromGallery: () => string;
	addPhotos: () => string;
	addFromGallery: () => string;
}

class English implements StringList {
	takePhoto = () => 'Take a photo';
	pickFromGallery = () => 'Pick from gallery';
	addPhotos = () => 'Add photos';
	addFromGallery = () => 'Add from gallery';
}

class Russian extends English {
	takePhoto = () => 'Сделать фото';
	pickFromGallery = () => 'Выбрать из галереи';
	addPhotos = () => 'Добавить фото';
	addFromGallery = () => 'Добавить из галереи';
}

class Armenian extends English {
	takePhoto = () => 'Լուսանկարել';
	pickFromGallery = () => 'Ընտրել պատկերասրահից';
	addPhotos = () => 'Ավելացնել լուսանկարներ';
	addFromGallery = () => 'Ավելացնել պատկերասրահից';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
