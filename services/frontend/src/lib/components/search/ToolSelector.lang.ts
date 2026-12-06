import { localize } from '$lib/locale';

interface StringList {
	operationMode: () => string;
	toolShow: () => string;
	toolHeight: () => string;
	toolDiameter: () => string;
	toolCircumference: () => string;
	toolChecklist: () => string;
	toolCamera: () => string;
}

class English implements StringList {
	operationMode = () => 'Which trees to show:';
	toolShow = () => 'all';
	toolHeight = () => 'missing height';
	toolDiameter = () => 'missing crown diameter';
	toolCircumference = () => 'missing circumference';
	toolChecklist = () => 'missing checks';
	toolCamera = () => 'missing photos';
}

class Russian extends English {
	operationMode = () => 'Какие деревья показывать:';
	toolShow = () => 'все';
	toolHeight = () => 'без высоты';
	toolDiameter = () => 'без диаметра кроны';
	toolCircumference = () => 'без обхвата';
	toolChecklist = () => 'без проверок';
	toolCamera = () => 'без фото';
}

class Armenian extends English {
	operationMode = () => 'Որ ծառերը ցույց տալ՝';
	toolShow = () => 'բոլորը';
	toolHeight = () => 'առանց բարձրության';
	toolDiameter = () => 'առանց հովանու տրամագծի';
	toolCircumference = () => 'առանց շրջագծի';
	toolChecklist = () => 'առանց ստուգումների';
	toolCamera = () => 'առանց լուսանկարների';
}

const getLocale = (): StringList => {
	return localize({
		en: new English(),
		ru: new Russian(),
		hy: new Armenian()
	});
};

export const locale = getLocale();
