# Kapılar Docker içinde koşar; host'a Rust ya da Node kurulmaz.
# CI'da araçlar yerel: `make qa RUST= NODE=`.
# Test kalitesi ve kanıt defteri betikleri (.claude/) depoda yoktur; varsa koşar.
SHELL := /bin/bash
KOK := $(CURDIR)
RUST := docker run --rm -v "$(KOK)":/app -v notlok-cargo:/usr/local/cargo/registry -v notlok-target:/target \
	-e CARGO_TARGET_DIR=/target -w /app notlok-rust
NODE := docker run --rm -v "$(KOK)":/app -v notlok-node-modules:/app/node_modules -w /app node:22-slim

.PHONY: olc qa imaj duzelt

# Rust araç imajı (clippy + rustfmt); yalnız tanımı değişince yeniden kurulur.
imaj:
	@[ -z '$(RUST)' ] || docker image inspect notlok-rust >/dev/null 2>&1 || docker build -q -t notlok-rust -f docker/rust.Dockerfile docker

# Hızlı kapı (≤30 sn): biçim, statik analiz, test kalitesi, çakışma işareti.
olc: imaj
	@set -eo pipefail; \
	sonuc() { echo "OLC: $$1"; }; trap 'sonuc KALDI' ERR; \
	if grep -rnE '^(<<<<<<<|>>>>>>>) ' --include='*.rs' --include='*.ts' --include='*.tsx' --include='*.css' --include='*.json' --include='*.md' src src-tauri/src src-tauri/core tests README.md; then sonuc 'KALDI (çakışma işareti)'; exit 1; fi; \
	$(RUST) sh -c 'cd src-tauri && cargo fmt --all --check && cargo clippy -q -p notlok-core --all-targets -- -D warnings'; \
	$(NODE) sh -c 'cmp -s package-lock.json node_modules/.kilit || { npm ci --silent && cp package-lock.json node_modules/.kilit; }; npx tsc --noEmit && npx biome ci --colors=off --error-on-warnings src tests'; \
	[ ! -f .claude/test-kalitesi.py ] || python3 .claude/test-kalitesi.py tests; \
	sonuc GEÇTİ

# Tam kapı: olc + tüm testler + ön yüz derlemesi + kanıt defteri.
qa: olc
	@set -eo pipefail; \
	sonuc() { echo "QA: $$1"; }; trap 'sonuc KALDI' ERR; \
	mkdir -p /tmp/claude-work; \
	$(RUST) sh -c 'cd src-tauri && cargo test -q -p notlok-core' 2>&1 | tee /tmp/claude-work/notlok-rust.log; \
	$(NODE) sh -c 'NO_COLOR=1 npx vitest run --reporter=dot && npx vite build --logLevel warn' 2>&1 | tee /tmp/claude-work/notlok-node.log; \
	[ ! -f .claude/kanit.py ] || python3 .claude/kanit.py durum; \
	rust=$$(grep -oE '[0-9]+ passed' /tmp/claude-work/notlok-rust.log | awk '{t+=$$1} END {print t+0}'); \
	node=$$(grep -oE 'Tests +[0-9]+ passed' /tmp/claude-work/notlok-node.log | grep -oE '[0-9]+' | head -1); \
	sonuc "GEÇTİ (Rust $$rust/$$rust, ön yüz $${node:-0}/$${node:-0})"

# Biçimi yerinde düzeltir.
duzelt: imaj
	@$(RUST) sh -c 'cd src-tauri && cargo fmt --all'
	@$(NODE) npx biome check --write src tests
