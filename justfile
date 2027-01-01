# X_eTaL-extensions tasks. Recipes call scripts/*.sh, which hold the
# logic and work without just too. `just` alone lists the recipes.

set positional-arguments

# This repository's port (each X_eTaL repo has its own, so one demo per
# repo can run at once): the site preview, trunk, the web extension.
port := "8470"

# Python is the uv virtual environment's (just venv), never the system's:
# .venv/bin is first on PATH for every recipe, the scripts it runs and
# the Blender launcher's python3.
export PATH := justfile_directory() / ".venv/bin" + ":" + env_var("PATH")
export VIRTUAL_ENV := justfile_directory() / ".venv"

# List the recipes
default:
    @just --list

# Get and build X_eTaL at its known-good commit (XETAL_COMMIT): clone into work/xetal, bin/xetal
xetal:
    scripts/xetal.sh

# The known-good X_eTaL: its commit and the binary's version
xetal-version:
    @cat XETAL_COMMIT
    @"$(scripts/build-xetal.sh)" --version | head -1

# Evaluate an expression with the known-good xetal: just eval "'+ r_/ 1 2 3"
eval expr:
    @"$(scripts/build-xetal.sh)" eval -e "$1"

# For a host in another repository (docs/hosts.md): work/xetal as a link to the host's X_eTaL clone: just link-xetal DIR
link-xetal dir:
    scripts/link-xetal.sh "$1"

# Check the known-good X_eTaL: the clone is at XETAL_COMMIT and unedited; the CLI builds and answers
check-vendor:
    scripts/check-vendor.sh

# Build every crate and extension (the extensions' shared libraries land in target/debug/)
build: xetal
    cargo build --workspace

# This repo's Rust: fmt, clippy (warnings are errors), tests
check-rust:
    scripts/check-rust.sh

# Run the Rust tests (optionally one crate): just test xetal-ext-abi
test crate="":
    @if [ -n "$1" ]; then cargo test -p "$1"; else cargo test --workspace; fi

# Clone X_eTaL-libraries at LIBRARIES_COMMIT into work/libraries (its Eigencube solver); print the path
libraries:
    scripts/libraries.sh

# Get the separate physical Tang Nano 1K calculator at HEX1000_COMMIT
hex1000:
    bash scripts/hex1000.sh

# Run a program with the bridge host and every extension here: just run-x FILE [ARGS]
run-x file *args:
    @cargo build -q --workspace
    @XETAL_PATH="$(scripts/libraries.sh)" target/debug/xetal-x --ext extensions run "$@"

# The loaded extensions and their functions
ext-list:
    @cargo build -q --workspace
    @target/debug/xetal-x --ext extensions --ext-list

# xetal-x matches the vendored xetal on every vendored demo
check-xetal-x:
    scripts/check-xetal-x.sh

# Run one extension's recipe: just ext hello test (see extensions/NAME/justfile)
ext name *args:
    @just -f "extensions/$1/justfile" "${@:2}"

# Every extension's reg-rs tests (and their layout)
test-exts:
    scripts/test-exts.sh

# Start an extension from templates/extension: just new-ext sqlite sq "SQLite databases"
new-ext name alias what:
    scripts/new-ext.sh "$1" "$2" "$3"

# The live pages' crates: fmt, clippy, native tests, wasm32 build
check-web:
    scripts/check-web.sh

# Build the live site into pages/ (commit it; a push publishes it)
pages:
    scripts/build-pages.sh

# pages/ is what a fresh build makes (in the gate)
check-pages:
    scripts/check-pages.sh

# Every export documented (## above it) and every ## >> example run
check-docs:
    scripts/check-docs.py

# The cross-referenced docs (xetal doc) into pages/doc
doc:
    scripts/doc-site.sh

# Preview pages/ as GitHub Pages serves it, at http://127.0.0.1:8470/X_eTaL-extensions/
serve-pages:
    @rm -rf target/serve && mkdir -p target/serve && ln -s "$PWD/pages" target/serve/X_eTaL-extensions
    @echo "http://127.0.0.1:{{port}}/X_eTaL-extensions/"
    @python3 -m http.server {{port}} --bind 127.0.0.1 --directory target/serve

# A fresh user's first run: clone, build, run release 1's programs (just walkthrough [URL])
walkthrough *url:
    scripts/walkthrough.sh "$@"

# The render farm: this machine's share of Blender work, by its host name (docs/farm.md): just farm check | plan | run JOB | status | collect JOB | encode JOB | bench
farm *args:
    @scripts/venv.sh --check 2>/dev/null || scripts/venv.sh
    @scripts/farm.py "$@"

# docs/status.md, what works today, regenerated
status-doc:
    scripts/status.py

# List the demos (EXT NAME and what each shows)
demos:
    @scripts/demos.sh

# Run a demo: just demo sqlite notebook (extra args go to xetal-x run, e.g. --echo)
demo ext name *args:
    @scripts/demos.sh "$@"

# The earthquake report on the live USGS feed (fetches it: the network)
live-quakes:
    @scripts/demos.sh http quakes-live

# Record the demo videos (vhs, ffmpeg, gif2webp; headless, nothing on screen): just videos [EXT [NAME]]
videos *ext:
    scripts/videos.sh "$@"

# American spellings only: the check (and its self-test)
check-spelling:
    scripts/check-spelling.py --self-test
    scripts/check-spelling.py

# The full pre-commit gate
gate *args:
    scripts/gate.sh "$@"

# Stop a trunk serve left running (it rebuilds on every change and holds the cargo lock)
stop-serve:
    scripts/check-busy.sh --stop

# Make the uv virtual environment (.venv, a uv-managed CPython 3.12) every Python script runs in
venv:
    scripts/venv.sh

# Install the videos' font, JuliaMono (APL and math symbols), pinned, in work/fonts
font:
    scripts/font.sh

# Run the literate documents (docs/literate/*.org): draw each block, record its result
literate *docs:
    scripts/literate.sh "$@"

# The literate documents are current (their results and drawings, their listings match the code)
check-literate:
    scripts/literate.sh --check

# A quick gate for commits that change no code (recordings, docs, goldens): about 20 s
check-quick:
    scripts/check-quick.sh

# Show the agentrail saga state and the current step
status:
    agentrail status

# Open the saga plan
plan:
    @cat docs/plan.md

# The never-deferred checks: no build warning and clippy -D warnings, every Cargo workspace or those under the directories named (docs/toolchain.md)
warnings *dirs:
    scripts/check-warnings.sh {{dirs}}

# After rustup update: move rust-toolchain.toml to the new stable (or VERSION) and run the warning check
toolchain-bump *version:
    scripts/toolchain-bump.sh {{version}}
