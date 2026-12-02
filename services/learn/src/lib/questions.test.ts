// @vitest-environment node
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { QUESTIONS, getRandomQuestions } from './questions';

const staticLearn = fileURLToPath(new URL('../../static/learn/', import.meta.url));

const imagePath = (image: string): string => join(staticLearn, image.replace(/^\/learn\//, ''));

describe('getRandomQuestions', () => {
	it('returns ten unique questions', () => {
		const questions = getRandomQuestions();

		expect(questions).toHaveLength(10);
		expect(new Set(questions).size).toBe(10);
	});

	it('keeps every correct answer among the shuffled options', () => {
		for (const question of QUESTIONS) {
			for (const answer of question.correct) {
				expect(question.options).toContain(answer);
			}
		}

		for (const question of getRandomQuestions()) {
			for (const answer of question.correct) {
				expect(question.options).toContain(answer);
			}
		}
	});

	it('references images that exist under static/learn', () => {
		for (const question of QUESTIONS) {
			expect(existsSync(imagePath(question.image)), question.image).toBe(true);
		}
	});
});
