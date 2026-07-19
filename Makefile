BUF_VERSION := v1.72.0
BUF := go run github.com/bufbuild/buf/cmd/buf@$(BUF_VERSION)

.PHONY: all sync generate lint breaking build rust example js as test e2e clean

all: lint build test e2e

# Mirror .proto files from ../gameap-api (override with GAMEAP_API_DIR).
sync:
	scripts/sync-protos.sh

# Regenerate all language outputs (requires network for buf remote plugins and
# assemblyscript/node_modules for the local as-proto-gen plugin).
generate: assemblyscript/node_modules
	$(BUF) generate

lint:
	$(BUF) lint

breaking:
	$(BUF) breaking --against '.git#branch=main'

build: rust js as

rust:
	cd rust && cargo build --workspace

# Build the example plugin to wasm (the artifact the panel loads).
example:
	cd rust && cargo build -p server-logger --target wasm32-wasip1 --release

test:
	cd rust && cargo test --workspace

# ABI acceptance gate: run the example plugin under a mini wazero host.
e2e: example
	cd test/e2e && go test ./...

js: js/node_modules
	cd js && npm run build

as: assemblyscript/node_modules
	cd assemblyscript && npm run check

js/node_modules:
	cd js && npm install

assemblyscript/node_modules:
	cd assemblyscript && npm install

clean:
	rm -rf rust/target js/dist js/node_modules assemblyscript/node_modules assemblyscript/build
