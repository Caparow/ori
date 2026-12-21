# Ori development

# Environment

## Passthrough

- `HOME`
- `CHROME_BIN`
- `TUI_TMUX`

# action: baboon

Regenerate the service bindings, OpenAPI schemas, TypeScript declarations and browser bundle.

```bash
baboon --model-dir models \
  :rust --output api/rust --rs-async-services=true \
    --generate-json-codecs-by-default=true --generate-ueba-codecs-by-default=true \
  :typescript --output api/typescript --ts-async-services=true --ts-maps-as-records=true \
    --generate-json-codecs-by-default=true --generate-ueba-codecs-by-default=true \
  :python --output tests/ori_api \
    --generate-json-codecs-by-default=true --generate-ueba-codecs-by-default=true \
  :openapi --output api/openapi
rm -rf api/declarations
tsc --target ES2022 --module ESNext --moduleResolution bundler --strict \
  --declaration --emitDeclarationOnly --rootDir api --outDir api/declarations api/index.ts
bun build api/index.ts --target browser --outfile api/browser.mjs --minify
```

# action: build

Build the daemon from the checked-in bindings.

```bash
weak action.baboon
cargo build --locked
```

# action: check

Run formatting checks, Clippy and Rust tests.

```bash
weak action.baboon
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

# action: coverage

Run the instrumented public suites and report Rust and JavaScript coverage.

```bash
dep action.baboon
python3 tests/coverage.py
```

# action: pi

Build and test the Pi workspace and run the interactive terminal checks.

```bash
dep action.build
export ORI_BIN="$PWD/target/debug/ori"
npm --prefix pi install --no-package-lock
npm --prefix pi test
node --test pi/ori/tests/ui-terminal.mjs
```
