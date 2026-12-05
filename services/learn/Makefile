build:
	npm run build

check: lint
	npm run check
	$(MAKE) test

deploy:
	npm run build
	npx wrangler pages deploy ./build --project-name=trees-of-yerevan-learn --branch=master

dev:
	npm run dev -- --host

format:
	npm run format

install:
	npm ci

lint:
	npm run lint && npm run format-check

test:
	npm run test:unit -- run

.PHONY: build check deploy dev format install lint test
