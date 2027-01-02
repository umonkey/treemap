CR_USER = umonkey
SERVICES = services/backend services/chatbot services/osm-bot services/frontend services/learn services/extractor
CHANGED_SERVICES = $(shell git status --porcelain | grep "^.. services/" | cut -c 4- | cut -d/ -f1,2 | sort -u | tr '\n' ' ')
CTAGS ?= ctags
TAG_DIRS = services/backend services/chatbot

.PHONY: check check-all check-spec tags

help:
	@echo "Development steps:"
	@echo ""
	@echo "make build                 -- compile backend and frontend"
	@echo "make check                 -- run checks for changed services"
	@echo "make check-all             -- run checks for all services"
	@echo "make check-spec            -- lint the OpenAPI specification"
	@echo "make tags                  -- generate ctags index for Rust symbols"
	@echo "make start                 -- run the development version"
	@echo "make sql                   -- run sqlite3 in backend container"

build:
	docker compose build

build-combined:
	docker build -t treemap:latest -f Dockerfile .

check:
	@if [ -z "$(strip $(CHANGED_SERVICES))" ]; then \
		echo "No changed services; run 'make check-all' to check all services."; \
	else \
		set -e; for service in $(CHANGED_SERVICES); do \
			if [ -f $$service/Makefile ]; then \
				$(MAKE) -C $$service check; \
			fi; \
		done; \
	fi

check-all:
	@set -e; for service in $(SERVICES); do \
		$(MAKE) -C $$service check; \
	done

check-spec:
	npx -y @redocly/cli@2 lint --config docs/specs/redocly.yaml docs/specs/OpenAPI.yaml

tags:
	@command -v $(CTAGS) >/dev/null 2>&1 || { \
		echo "error: '$(CTAGS)' not found."; \
		echo "Install Universal Ctags (Rust support is required):"; \
		echo "  Debian/Ubuntu: sudo apt install universal-ctags"; \
		echo "  macOS:         brew install universal-ctags"; \
		exit 1; \
	}
	@$(CTAGS) --list-languages 2>/dev/null | grep -qx Rust || { \
		echo "error: '$(CTAGS)' does not support Rust."; \
		echo "Install Universal Ctags; Exuberant Ctags and BSD ctags are not sufficient."; \
		exit 1; \
	}
	@$(CTAGS) --recurse --languages=Rust --fields=+n \
		--sort=yes --exclude=target --exclude=.git \
		-f tags $(TAG_DIRS)
	@echo "Generated ./tags ($$(wc -l < tags | tr -d ' ') entries)."

format-docs:
	@echo "Formatting Markdown documents..."
	@npx -y prettier --list-different --write *.md $(shell find ./docs ./.agents -name "*.md")

format:
	for service in $(CHANGED_SERVICES); do make -C $$service format; done

push:
	echo $(CR_TOKEN) | docker login ghcr.io -u $(CR_USER) --password-stdin
	docker tag treemap:latest ghcr.io/$(CR_USER)/treemap:latest
	docker push ghcr.io/$(CR_USER)/treemap:latest
	docker rmi ghcr.io/$(CR_USER)/treemap:latest

start:
	docker compose up

start-prod:
	docker compose -f compose.prod.yaml up

load-dev:
	vegeta attack -targets=dev/loadtest-dev.txt -rate=30 -duration=30s | vegeta report

load-prod:
	vegeta attack -targets=dev/loadtest-prod.txt -rate=30 -duration=30s | vegeta report

logs:
	ssh -t $(REMOTE_HOST) cd treemap \; lazydocker

console:
	ssh -t $(REMOTE_HOST) bash

shell:
	ssh -t $(REMOTE_HOST) cd treemap \; docker compose -f compose.prod.yaml -p trees exec backend bash

rebuild-backend:
	docker compose build backend
	docker compose up backend -d

sql:
	docker compose run --rm backend sqlite3 /app/var/database.sqlite

rsql:
	ssh -t $(REMOTE_HOST) cd treemap \; docker compose -f compose.prod.yaml -p trees exec backend sqlite3 var/database.sqlite
