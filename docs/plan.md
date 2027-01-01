# X_eTaL-extensions -- Implementation Plan

Native extensions for X_eTaL (the eXperimental Extensible Typed Array
Language, developed in `../X_eTaL`): independently built Rust
libraries (`.dylib` / `.so`, C ABI) that add capabilities the
interpreter does not have -- hashing, regular expressions, clocks,
fast linear algebra, image files -- each wrapped in an ordinary `.xtl`
facade library so a program uses it like any other library, and,
once X_eTaL supports them, `.xtlm` macro helpers that generate those
facades. The ideas come from `docs/research.txt` (archival, not
normative; a copy of `../X_eTaL-libraries/docs/research.txt`); the
architecture follows `../../sw-ml-study/demo-extensions`, which did
the same for sw-MLPL; the process follows `../X_eTaL-demos`,
`../X_eTaL-games` and `../X_eTaL-libraries`.

Development is driven by agentrail sagas (one active saga in
`.agentrail/`, finished sagas archived to `.agentrail-archive/`).
Every step ends with the gate (`just gate`), docs updated
(`README.md`, `CHANGES.md`, this plan, `docs/xetal-asks.md`, the
extension's page), a sane `.gitignore`, a detailed commit to `main`
(with the `.agentrail/` changes), `agentrail complete`, and a push.

## Priorities (research4, 2026-10-03)

`../X_eTaL/docs/research4.txt` reprioritizes the ecosystem for a wider
launch: stabilize, synchronize, explain -- no new feature sagas. For
this repository:

- Extensions are not the critical path. The launch needs one useful,
  nontrivial extension working end to end (ordinary X_eTaL -> typed
  facade -> stable ABI -> native capability): sqlite and its notebook
  make the point. Audio and 3D (the media saga) are post-launch
  follow-ups; web, image, linalg, http and digest too.
- The ABI and the `ext:` bridge are labeled experimental; the native
  typed hook (E1, X_eTaL Saga 23) can follow the launch.
- `.xtlm` is the middle of "libraries extend the vocabulary; macros
  extend the language; native extensions extend the machine", and
  this repo is one of its three waiting consumers (the binding macro,
  Saga 8): be ready to ship it the day it lands.
- Fix what a first user would trip on (the promotion-blocker list
  below), keep the asks and status synchronized with upstream, and be
  part of a tagged, known-compatible six-repo snapshot.

Order now: Saga 6 (launch) first; Saga 8's binding macro as soon as
`.xtlm` lands (it has); everything else after the launch. The launch
was postponed (2026-10-05); the user said to proceed, so Saga 9 (web)
starts now.

### Promotion blockers (this repository)

| Blocker | Where | State |
| ------- | ----- | ----- |
| `xetal-x --version` does not say it is `xetal-x`, nor this repository's commit (it prints the vendored CLI's block) | here | fixed: a first line `xetal-x 0.1.0 (X_eTaL-extensions SHA): the vendored X_eTaL CLI below, with native extensions (experimental)`; checked in the gate |
| an extension's error points into its facade, not the calling line | upstream (E5) | filed |
| `xetal --draw DIR run FILE` misparses (`run --draw` works) | upstream (E6) | landed (vendored f823212) |
| programs need `xetal-x`, not `xetal` (the text bridge) | upstream (E1, Saga 23) | filed; labeled experimental |
| the first-user path: `just demos`, `just demo EXT NAME`, `just walkthrough` from a fresh clone | here | done (release 1); re-run in launch step 3 |

## Guiding principle

X_eTaL's "Extensible" has two axes (research.txt):

| Axis | Mechanism | Lives in |
| ---- | --------- | -------- |
| what programs can **do** | native code behind an X_eTaL facade: a Rust `cdylib` exporting one C-ABI descriptor, loaded by the host, called from `.xtl` | **this repo** |
| what programs can **say** | `.xtlm` macro libraries, `(String, String) -> String` run before parsing | `../X_eTaL-libraries` (samples); here only macro helpers for bindings, once X_eTaL has `.xtlm` |

research.txt's rule for the native axis: the FFI primitive (`[]S_VO`)
is an implementation boundary, not something application code should
see. A program writes `"dg:" u_se< "Digest"` and `dg:s_ha256 "abc"`;
whether `dg:s_ha256` is X_eTaL, Rust or C is the facade's business.

An extension earns its place when it does something X_eTaL cannot do
at all (the clock, regular expressions, binary files) or cannot do
fast enough (hashing, dense linear algebra), and it is small enough
to read in one sitting.

## Where X_eTaL is (at XETAL_COMMIT)

- No FFI. `[]S_VO` is reserved for "channels to special facilities
  (graphics, a Rust dynamic library)" (lang-choices QD4, section 15;
  X_eTaL plan "Later -- system I/O"), not designed or built.
- `.xtlm` macro libraries are decided (MC10-MC13) and planned as
  X_eTaL Saga 19, not built.
- The one host hook is the **store** (`xetal_store::install(Arc<dyn
  Store>)`): the host decides what `[]N_GET path`, `t []N_PUT path`,
  `[]R_EAD @` and `[]S_HOW svg` do (the browser maps them to local
  storage and a pane). That is enough for a text channel -- exactly
  APL's shared-variable model, after which `[]S_VO` is named.

So extensions are built, loaded and tested from Rust today; programs
reach them through a bridge host (decision A6) until X_eTaL has a
native hook (ask E1), and then the facades switch with no change to
programs.

## Architecture decisions

| # | Decision | Why |
| - | -------- | --- |
| A1 | X_eTaL at a **known-good commit**, not a copy (revised 2026-10-05, `../X_eTaL/docs/vendoring.md`): `XETAL_COMMIT` holds the full SHA; `just xetal` (`scripts/xetal.sh`) clones X_eTaL into `work/xetal/` (gitignored), checks the commit out, builds the CLI and links `bin/xetal`; this repo's crates (`xetal-x`, the bridge, the page crates) build on the clone by path. Moving on is a one-line change, at a saga start or when an ask lands, in its own commit with the gate re-run. (Until then, `vendor/xetal/` held a source snapshot: 657 tracked files.) | X_eTaL moves fast; extensions need a recent but stable interpreter, refreshed deliberately, never mid-step -- without tracking its source. |
| A2 | **One Cargo workspace** at the root for this repo's crates (`crates/*`, `extensions/*/rust`), separate from X_eTaL's own workspaces (in its clone); everything builds into `./target` (`.cargo/config.toml`). | One `cargo test` covers the ABI, SDK, loader and every extension. |
| A3 | **ABI V1** (`crates/xetal-ext-abi`, `docs/abi-v1.md`): every extension exports one symbol, `xetal_extension_v1`, returning a `#[repr(C)]` descriptor: size and ABI version first, name and version (UTF-8 slices), a bounded table of functions (name, arity 0 to 2, the X_eTaL type signature such as `Char -> Char`, a one-line doc, the trampoline), a reserved field that must be zero. Values carry a fixed-width tag and a payload: X_eTaL's scalars (Bool, Int as i64, Float as f64), text (UTF-8, a Char vector) and dense row-major arrays of Bool, Int, Float or Char of rank 0 to 9; an error is a code and a message. Bounded: 64 Mi elements per value, 16 KiB of descriptor text, 1,024 functions. | demo-extensions' ABI V1, reduced to X_eTaL's types; the size/version prefix and zero reserved fields reject layout drift; the signature lets a future native hook (E1) type the function without a facade. |
| A4 | **Safety at the boundary.** Validation is the only unsafe pointer-reading code; it copies everything into owned Rust values before registration. Rust panics inside an extension are caught in the extension (SDK trampolines) and returned as an error status, never unwound across `extern "C"`. A result lives in storage the extension keeps until its next call on the same thread; the host copies it at once. | Unwinding across C is undefined; a loader that keeps foreign pointers is a use-after-free waiting to happen. |
| A5 | **SDK and loader.** `crates/xetal-ext-sdk`: what an author writes (a `xetal_extension!` macro over plain Rust functions of `&[Value] -> Result<Value, String>`), generating the descriptor and the panic-safe trampolines, keeping each result until the next call. `crates/xetal-ext-loader`: resolves a package, `libloading`s it, validates, and registers its functions under the extension's namespace, checking arity before every call, keeping the `Library` alive as long as any function. The same descriptor can also be linked statically (tests, the browser later). | The author never writes `unsafe`; the host never trusts the extension. |
| A6 | **A bridge host until X_eTaL has a native hook.** `crates/xetal-x`: X_eTaL's interpreter (its CLI, from the clone) plus the loader, installing a store that routes paths starting `ext:` to native functions and everything else to the disk: `request []N_PUT "ext:digest/sha256"` calls the function on the request text and keeps the reply; `[]N_GET "ext:digest/sha256"` takes it. It is a documented workaround (ask E1), text-only (numbers cross as `f_ormat` / `n_umbers` text), and every facade hides it behind ordinary functions so programs never see it. Programs run with `xetal-x run FILE` instead of `xetal run FILE`. | Lets every extension be used end to end from X_eTaL today with no change to X_eTaL; it is APL's shared-variable channel, the model `[]S_VO` names. Replaced when E1 lands. |
| A7 | **An extension is a self-contained directory**, `extensions/<name>/` (the user's rule, 2026-10-02): `extension.toml` (the manifest); `justfile` (its own recipes: build, test, reg, demos); `rust/` (its Rust library crate, a `cdylib` + `rlib`, with its Rust tests); `lib/` (its X_eTaL sources: the facade `<Name>.xtl`, and `<Name>.xtlm` macros when X_eTaL has them -- one directory, as X_eTaL looks for both together, MC11); `tests/` (reg-rs tests: `*.rgt` commands with committed `.out`/`.err` baselines, `REG_RS_DATA_DIR` pointing there, and the `*.xtl` programs they run); `docs/` (its pages, `docs/README.md` first); `demos/` (programs that show it off, each with a README section and a reg-rs test). The repo's `just` recipes delegate to each extension's. | Each extension can be read, built, tested and moved on its own; the layout is the same for every one. |
| A8 | **Facade conventions** follow X_eTaL's style guide (lang-choices section 16) and `../X_eTaL-libraries` A6: `UpperCamel.xtl`, exports under `l:`, private helpers unprefixed, predicates `?`, effects `!`, a header with the import line and recommended alias, no export shadowing a built-in, no name shadowing a standard library. Exports are typed as if native (ordinary X_eTaL types), so the facade's types are pinned (`xetal type`) and survive the switch from the bridge to E1. | The facade is the extension's interface; its types are the contract. |
| A9 | **Pure fallbacks where cheap.** When an extension's function has a reasonable pure X_eTaL definition (CRC-32, a small determinant), the facade's tests compare native and pure results; the pure version is not exported. Where there is none (the clock, regular expressions), there is no fallback. | Golden behavior is cross-checked, not only self-consistent. |
| A10 | **Macro helpers wait for X_eTaL** (ask E2, X_eTaL MC10-MC13): a `.xtlm` that turns a signature into a facade function (`"f64 f64" ffi:b_ind< "linalg/det"`). Designed in docs/ffi-macro.md; built in Saga 8 once `.xtlm` landed. | As in `../X_eTaL-libraries` A9. |
| A11 | A missing X_eTaL feature or bug an extension uncovers is **not** fixed here nor hidden: it goes in `docs/xetal-asks.md` (status, kind, extensions, why, minimal repro, workaround) and on the extension's page. | X_eTaL owns its language decisions; this repo is a consumer. |
| A12 | **Names, not homes**: an extension is identified by its name (`digest`), never a GitHub coordinate (the repos may move to `sw-array-languages`, research.txt). `just` is the entry point (recipes call `scripts/*.sh`); `CHANGES.md` gets a line for every commit; docs are ASCII-only markdown (`sw-markdown-checker`). | Same process as the sibling repos. |
| A13 | Dependencies are few, well known and permissively licensed (`libloading`, and per extension e.g. `rusqlite` with bundled SQLite, `axum`/`tokio`, `ureq`, `image`, `nalgebra`); each extension's page lists its crates. Nothing is downloaded at run time except by the http extension, on request. | Small, auditable extensions. |
| A15 | **Practical extensions, state named by path.** ABI V1 has no handles, so state lives where a path names it (an SQLite file per call, opened and closed by the extension) or inside the extension (a server's request queue). Handles (tag 7, reserved) are added only when a demo needs them. The web extension keeps axum's async world inside the extension: a background thread runs the server and queues requests; X_eTaL pulls the next request and posts its reply (callback-free, as demo-extensions' http-server), so the program drives. Network tests use loopback only; live fetches are opt-in recipes. | The user's choices (2026-10-02): practical demos, axum, loopback tests, path-based state. |
| A14 | **Copied from demo-extensions, never dependent on it.** Design, docs and code from `../../sw-ml-study/demo-extensions` (same author, MIT) may be copied and adapted to X_eTaL's types, with the source file noted in a comment; no Cargo path, git or build dependency on that repo or on sw-MLPL. | Reuse proven work while this repo builds and moves on its own. |

## Layout

```
crates/
  xetal-ext-abi/         the C ABI V1: layout, values, validation
  xetal-ext-sdk/         what extension authors use (xetal_extension!)
  xetal-ext-loader/      packages, dynamic loading, registry
  xetal-ext-bridge/      the ext: channel: ExtStore and the protocol, for any host
  xetal-x/               the bridge host: X_eTaL's CLI + loader + ExtStore
web/shell/               the live pages' shared Yew crate and stylesheet
images/                  the logo and the red favicon
extensions/<name>/       one self-contained directory per extension
  extension.toml         the package manifest
  justfile               its recipes (build, test, reg, demo)
  rust/                  its Rust library crate (cdylib + rlib) and Rust tests
  lib/                   <Name>.xtl, the facade (and <Name>.xtlm, later)
  tests/                 reg-rs tests: *.rgt, .out/.err baselines, *.xtl programs
  docs/                  README.md (its page), and any further pages
  demos/                 programs showing it off
  web/                   its live page (a Yew app; its own Cargo workspace)
templates/extension/     what just new-ext copies
docs/plan.md             this plan
docs/xetal-asks.md       what the extensions need from X_eTaL
XETAL_COMMIT             the known-good X_eTaL commit
work/xetal/              X_eTaL cloned at it by just xetal (ignored by git; never edited)
bin/xetal                its CLI (a link; ignored by git)
scripts/                 the logic behind the just recipes
```

## The catalog

Release 1 (research3.txt in ../X_eTaL, "Do SQLite", accepted
2026-10-03): **hello + clock + sqlite**, with the data notebook as the
flagship demo -- one serious extension that proves the boundary on
something X_eTaL should not reinvent, rather than many half-done ones.
Everything else below is roadmap, labeled so in the README, and waits
until after release 1.

Chosen with the user (2026-10-02): four flagship demos built on
practical crates, a few small supporting extensions, and hello as the
teaching example. Aliases are recommendations (the importer chooses,
MC3), distinct from the standard libraries' (`c:`, `m:`, `s:`) and
`../X_eTaL-libraries`'.

Flagship demos:

| Demo | Extensions | What it shows |
| ---- | ---------- | ------------- |
| data notebook | sqlite | a CSV loaded into SQLite, SQL selects, X_eTaL arrays compute group-bys, histograms and a linear fit, an SVG chart (`[]G_RID`); SQL and arrays complement each other |
| X_eTaL on the web | web, sqlite | a live page recomputing Life or Mandelbrot as SVG on each request; a TodoMVC persisted in SQLite; the X_eTaL program is the request loop |
| photo lab | image, linalg | a photo as an n by m by 3 array: filters and edges by rotation, PNG out; SVD compression at several ranks |
| fetch and analyze | http | live data (the USGS earthquake CSV feed, opt-in) summarized and plotted; tests fetch from the web extension on loopback |

Extensions:

| Extension | Facade, alias | What | Native crates | Saga |
| --------- | ------------- | ---- | ------------- | ---- |
| hello | `Hello`, `hx:` | the smallest proof of the boundary: an answer, add, echo, shout, sum, kinds, a typed error, a contained panic | none | 1-2 |
| clock | `Clock`, `ck:` | wall-clock time (Unix seconds, ISO 8601 text), a monotonic millisecond counter; measures the bridge's cost | std | 2 |
| sqlite | `Sqlite`, `sq:` | `db sq:e_xec sql` (statements, changed-row count), `db sq:q_uery sql` (a result as a Char matrix of cells, or numeric columns), parameters bound from a vector, CSV import; files confined to the directories given | `rusqlite` (bundled) | 3 |
| web | `Web`, `wb:` | `wb:s_erve! port` (axum on a background thread, loopback by default; this repo's port 8470 unless given), `wb:n_ext! @` (the next request: method, path, query, body), `wb:r_eply! response` (status, content type, body); static files from a directory | `axum`, `tokio` | 4 |
| image | `Image`, `im:` | read PNG/JPEG as an n by m by 3 (or n by m) Int array, write one as PNG, resize | `image` | 5 |
| linalg | `Linalg`, `la:` | determinant, inverse, solve, least squares, symmetric eigenvalues, SVD on Float matrices | `nalgebra` | 5 |
| http | `Http`, `ht:` | bounded GET (size, time, redirects limited) of text | `ureq` | 6 |
| digest | `Digest`, `dg:` | SHA-256 and CRC-32 (supporting: content checks of fetched data) | `sha2`, `crc32fast` | 6 |
| process | `Process`, `pr:` | run other programs: an executable and a list of arguments (never a shell's command line), a directory, environment changes, standard input as text or bytes, a timeout; back the status or signal, both outputs as text or bytes, the time; several at once by Int ids; environment variables, a program's path, temporary directories (X_eTaL-VizForge's ask VE1, its engine) | `nix` | 21 |
| regex | `Regex`, `rx:` | match?, find, captures, replace, split (supporting: parsing text) | `regex` | later |
| cell (planned) | `Cell`, `ce:` | a robot assembly cell simulated: arms, tools, heat, solder, wire, a microscope; one command at a time from X_eTaL or an agent over MCP (docs/cell-design.md) | `parry3d`, `rmcp` | 17 |
| arrays (planned) | `Arrays`, `ar:` | binary array files: XTLARR01 and safetensors read into X_eTaL (a tensor, a slice, rows of it, its shape and names); later Byte arrays across the ABI (docs/plan.md, Saga 19) | none beyond `crates/xetal-arrayfile` (`serde_json` for the header) | 19 |
| tensors (planned) | `Tensors`, `tn:` | dense matrix kernels (matrix product, matrix-vector product, f32 accumulation) over arrays passed in or kept resident in native memory behind Int handles, loaded from array files past ABI V1's 64 Mi elements (docs/plan.md, Saga 20) | `matrixmultiply` (safe API); `crates/xetal-arrayfile` | 20 |

Held back: a native window for live animation (macOS wants windows on
the main thread, which the bridge does not give) and a tokenizer
(closer to the ML line, OMLETA, than to X_eTaL).

## Saga 1 -- foundation

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | scaffold | the agentrail saga; CLAUDE.md (AGENTS.md a symlink); README; COPYRIGHT; LICENSE; CHANGES.md; .gitignore; justfile; the gate (markdown); this plan; docs/xetal-asks.md; docs/research.txt (archival copy) |
| 2 | vendor-xetal | `just vendor [REF]`, `vendor/xetal/VENDORED`, `just xetal`, `xetal-version`, `eval`; `scripts/check-vendor.sh` in the gate; the snapshot in its own commit |
| 3 | abi | the root workspace; `crates/xetal-ext-abi`: descriptor, values, errors, validation and its tests (layout drift, bounds, bad UTF-8, duplicates, version mismatch); `cargo test`, `fmt`, `clippy` in the gate; docs/abi-v1.md (done) |
| 4 | sdk-hello | `crates/xetal-ext-sdk` (`xetal_extension!`, panic-safe trampolines, results kept until the next call); `extensions/hello` as a cdylib with its manifest; Rust tests of the descriptor (done) |
| 5 | loader | `crates/xetal-ext-loader`: manifests, the platform's artifact, `libloading`, validation, the registry (namespaces, arity, lifetime); hello loaded dynamically and statically, the same tests on both (done) |

Saga 1 retrospective: the boundary works end to end from Rust (25
tests: ABI contract, hello through raw trampolines, hello loaded from
its package and statically). Changes from the first plan: results are
kept in the extension until its next call (demo-extensions' model)
rather than freed by a callback; descriptors carry X_eTaL signatures
and arity is 0 to 2, as X_eTaL calls functions; a package's manifest is
`[extension]` with `name`, `version`, `abi`, `facade`, `library` (the
file stem), the library found under `native/<platform>/` or a build
directory.

## Saga 2 -- the bridge

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | host-probe | how a host runs a program with the vendored crates (the CLI's run path, the store hook); `crates/xetal-x` skeleton that runs a program exactly as `xetal run` does (goldens agree); asks for anything missing (done: the vendored CLI's modules compiled as `#[path]` modules, its `main` repeated with `ExtStore`; all 20 vendored demos identical, `scripts/check-xetal-x.sh` in the gate; ask E3) |
| 2 | layout | each extension a self-contained directory (A7): hello moved to `extensions/hello/{extension.toml,justfile,rust/,lib/,tests/,docs/,demos/}`; reg-rs wired (`scripts/reg-ext.sh`, per-extension `tests/` as `REG_RS_DATA_DIR`, `.tdb*` ignored); the root `just ext NAME RECIPE` and `just test-ext` delegating; `templates/extension/` and `just new-ext NAME`; the gate runs every extension's tests; this plan's new catalog and sagas |
| 3 | bridge | the `ext:` store (A6): the text protocol for arguments (text, numbers with shape, two arguments), replies and errors; reg-rs tests calling hello (done: docs/bridge.md; `?text`, `?chars=S`, `?int=S`, `?float=S`, `?bool=S` puts, the call as a get, `?shape` and `?kind`; the SDK keeps contained panics quiet) |
| 4 | hello-facade | `lib/Hello.xtl`, its reg-rs tests through the bridge, pinned facade types, a demo, hello's docs complete (done; `xetal-x` puts each package's `lib/` on `XETAL_PATH`; facade helpers apply `f_loat` so facade types match the native signatures; the template's facade carries the helpers) |
| 5 | clock | the clock extension end to end; the bridge's cost measured (calls per second, bytes per second) (done: now, iso, iso_of, millis; `ck:t_ime`; about 220,000 calls/s and 2.6 M Floats/s out and back; ask E4) |

## Saga 3 -- live

The extensions running in the browser (the user's request,
2026-10-02): Rust, Yew and WebAssembly pages published with GitHub
Pages, as `../X_eTaL-demos` publishes its demos, with the peers'
favicon in red (`images/favicon.ico`). A browser cannot load a shared
library, so a page links its extensions statically; the vendored
`xetal-play` runs programs against the store the page installs, and the
same `ExtStore` that `xetal-x` uses serves the facades (`u_se<` reads
`Name.xtl` from the store) and the `ext:` channel. Extensions whose
crates build for `wasm32` go live (hello, clock, digest, image,
linalg); sqlite, web and http stay native.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | bridge-lib | (done) `crates/xetal-ext-bridge`: `ExtStore` and the protocol out of `xetal-x`, generic over the inner store, also serving each extension's facade by name; a `static` feature on every extension (no unmangled entry, so several link into one binary; never enabled inside the root workspace); a native test running hello's tour through `xetal-play` with hello linked statically, matching its reg-rs golden; the loader's `libloading` behind a default `dynamic` feature, off for the browser |
| 2 | shell | (done) `web/shell`, the pages' shared Yew crate (adapted from X_eTaL-demos' microscope, copied not depended on): header with the logo, an editable program panel run in the browser, the output, decorated source, footer naming the vendored X_eTaL commit; its stylesheet; the red favicon |
| 3 | hello-live | (done) `extensions/hello/web/`: the tour, editable and run live; native tests of the page's model |
| 4 | pages | (done: https://softwarewrighter.github.io/X_eTaL-extensions/) `scripts/build-pages.sh` (trunk into `pages/NAME/`, a catalog `pages/index.html`), `.github/workflows/pages.yml` (publishes `pages/`), GitHub Pages enabled, README link |
| 5 | clock-live | (done) clock for `wasm32` (the browser's clock through `js-sys`), `extensions/clock/web/`: the bridge-cost demo live |

Saga 3 retrospective: hello and clock are live at
https://softwarewrighter.github.io/X_eTaL-extensions/ -- programs
editable and run in the browser, the extensions compiled to
WebAssembly and linked statically (the `static` feature lets two link
into one page), the same `ExtStore` serving facades and `ext:` in the
browser as on the command line. Found on the way: page crates must
build into their own `target/web/` (sharing `deps/` with the root
workspace mixed two builds of the ABI crate); std's clocks panic on
`wasm32`, so clock reads the browser's. In a browser the channel is
about ten times slower than natively (about 16,000 calls/s), which a
native hook (E1) would remove.

## Saga 4 -- sqlite, the data notebook, release 1

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | sqlite | (done) the sqlite extension: exec, query (cells as a Char matrix, numeric columns as Float), parameters, confinement to allowed directories, errors; Rust tests and reg-rs tests on a temp database |
| 2 | csv-import | (done) CSV into a table (native, `rusqlite` + a small CSV reader), and query results back as X_eTaL arrays |
| 3 | notebook | (done; NOAA/Scripps Mauna Loa CO2) demos/notebook: a bundled CSV (a public-domain dataset), SQL plus array analytics, an SVG chart; reg-rs golden |
| 4 | sqlite-live | (probed: feasible with rusqlite 0.40 + `sqlite-wasm-rs`, but it needs LLVM's clang to compile SQLite for wasm32 -- Apple's clang cannot. The user's decision, 2026-10-03: no SQLite in the browser; sqlite stays command-line only. Browser persistence (the browser's own storage) or a client/server split -- X_eTaL with extensions on a server, a WebAssembly X_eTaL without extensions as the browser UI, talking CRUD REST or WebSockets -- are possible later demos, but not extensions as such; the web saga is the natural home for the server side) whether SQLite runs in the browser (rusqlite on wasm32 via sqlite-wasm-rs or similar); if so with modest work, the notebook live; if not, why, and the catalog lists sqlite as command-line only |
| 5 | release-1 | (done) research3's checklist for this repo: README value proposition and the three-ways phrase ("libraries extend the vocabulary; macros extend the language; native extensions extend the machine"); roadmap extensions labeled; `docs/status.md`, what works today (this repo's column of the ecosystem dashboard, generated from manifests and tests where possible); stale-ask sweep against upstream (vendor refreshed if asks landed); the site's catalog lists every extension; a fresh-user walkthrough (clone, build, hello, clock, the sqlite notebook) as a recipe, run and fixed; retrospective; a release tag proposed to the user |

Saga 4 retrospective (release 1): sqlite is the serious extension
research3 asked for -- statements, numeric and text results, quoting,
confined paths, CSV import -- and the data notebook shows SQL and
X_eTaL each doing what it is good at on real data (Mauna Loa CO2).
Release 1 is hello + clock + sqlite: `docs/status.md` (generated,
checked by the gate) says what works today; the site's catalog lists
all three; a fresh clone builds with nothing but Rust and runs release
1's programs against their goldens (`just walkthrough`). Found on the
way: asks E5 (errors name the calling line) and E6 (`--draw` before
the subcommand); SQLite in the browser needs LLVM's clang. Upstream,
E1 is X_eTaL Saga 23 and E2 Saga 19; none of our asks has landed yet.

## Saga 5 -- media: the MP3 visualizer (paused: post-launch)

The user's request (2026-10-03): demos like demo-extensions' MP3 player
visualizer (docs/parity.md). Rust decodes and plays the audio and
renders 3D; X_eTaL analyzes each chunk and builds the scene as arrays.

Decisions:

- M1. The window belongs to the host. On macOS a window must live on
  the main thread, and X_eTaL runs a program on a worker thread. So
  `xetal-x` runs the CLI on a thread of its own and gives the main
  thread to a UI service (`crates/xetal-ext-ui`); a UI extension is
  linked statically into `xetal-x` and talks to the service through
  queues. A program pulls the next event (a frame tick, a key, close)
  and pushes changes: callback-free, as the web extension will be.
- M2. Retained scenes with stable ids, adapted (copied) from
  demo-extensions' `mlpl-native3d-scene` and `-window` (winit, wgpu):
  a program sends a polyline or points under an id once and patches
  it later; the camera orbits under the mouse.
- M3. Audio state lives in the extension under an Int id (a handle by
  convention, no ABI change): open a file, read bounded chunks for
  analysis, play on the device from a decode-ahead queue independent
  of the program's frame rate (Symphonia, CPAL).
- M4. A program loops with `p_ower` over a bounded number of frames;
  frames after quitting do nothing. (Tail calls or a while loop would
  be cleaner: asked upstream if needed.)
- M5. Test media is generated (tones by sox or ffmpeg, committed small,
  ours); personal media goes in an ignored `local-media/`.
- M6. Ogg Vorbis first (the user's preference, 2026-10-03): fixtures
  and the demo's default media are Ogg Vorbis (royalty-free by
  design); MP3 is supported too -- its patents expired around 2017 and
  Symphonia's decoder (pure Rust, MPL-2.0) needs no license.
- M7. Drawing: softbuffer (a CPU pixel buffer in a winit window) for
  both the canvas and the 3D scene. The scene was to use wgpu as
  demo-extensions does; drawing its lines and points on the CPU instead
  makes a frame identical with a window and without one, so the gate
  pins the pictures (revised 2026-10-03). wgpu waits until a scene
  outgrows the CPU. winit 0.30 for windows and events.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | parity | docs/parity.md; this saga |
| 2 | ui-host | (done) `crates/xetal-ext-ui` and `xetal-x` running the program off the main thread; a minimal window extension (an array shown as pixels, events back) proving the loop; headless tests of the queues |
| 3 | scene3d | the scene extension: retained lines and points by id, colors, camera, events; a wireframe cube demo |
| 4 | audio | the audio extension: open, info, chunks (2 by n Floats), play, pause, seek, position, close; tests on generated MP3 and Ogg fixtures |
| 5 | spectrum | (done in Saga 7) demos/spectrum: the visualizer in X_eTaL (spectrum by inner product, radial spokes, keys); headless tests of the analysis on fixtures; an interactive smoke |
| 6 | media-release | docs, parity updated, status, retrospective |

Paused 2026-10-03 after step 2 (research4: post-launch), resumed the
same day as Saga 7 (visualizer) while `.xtlm` is not ready upstream. Done: the
parity page, the UI host, canvas with headless frames, the recordings
site. The scene extension's model is on branch `wip/media-scene`;
audio and the visualizer wait.

## Saga 6 -- launch

Research4's work for this repository (see Priorities).

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | reprioritize | this section and Priorities; media paused (scene WIP on branch `wip/media-scene`); ABI and bridge labeled experimental |
| 2 | blockers | (done) this repo's blockers fixed (`xetal-x --version`); upstream ones tracked |
| 3 | audit | (done: every ask is in X_eTaL's queue, none landed, vendor kept) asks and status against upstream; vendor refreshed if anything landed; walkthrough from GitHub |
| 4 | xtlm-ready | (done: docs/ffi-macro.md; docs/ffi/Hello.xtl, the expected expansion, tested by reg-rs) `Ffi.xtlm` designed against MC10-MC13, expansions written down, ready for the day `.xtlm` lands |
| 5 | snapshot | a version for the six-repo compatible snapshot (tag with the user's yes). Waits on X_eTaL's web-release (its queue item 10: "a version and a tag, a known-compatible snapshot"); no sibling repo is tagged yet. Then: vendor that release (own commit, goldens re-run), tag this repo to match, notes from CHANGES.md since v0.1.0 |

## Saga 7 -- visualizer (done)

The media saga resumed while `.xtlm` waits upstream: scene (retained
3D lines and points, CPU-drawn so frames are pinned headless), audio
(Symphonia, CPAL, a virtual clock for tests) and the music visualizer
(`just demo audio spectrum`), recorded headlessly with its music and
checked live once with the user's go (the window and the program's
end; the sound by the user's ear). Found on the way: the scripted
events queue capped recordings at 256 frames; debug builds are too
slow for 60 frames a second (`just demo` runs release); macOS bash 3.2
and empty arrays. Parity with demo-extensions' visualizer reached
(docs/parity.md). Step 5, the array synthesizer (sound out of arrays,
`just demo audio synth`), and step 6, a live oscilloscope (`just demo
audio scope`), followed at the user's request; both checked live, the sound
confirmed by the user. Camera input and ONNX
models are notes only (docs/ideas.md).

## Saga 8 -- macros

`.xtlm` landed upstream (ask E2) with the `--draw` fix (E6): "macros
extend the language" made real here. The binding macro writes every
facade function from a one-line signature (docs/ffi-macro.md).

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | vendor-refresh | (done) X_eTaL f823212 vendored; xetal-x follows the CLI's new `main`; every golden unchanged, 21 demos identical |
| 2 | devendor | (done) X_eTaL at `XETAL_COMMIT`, cloned into `work/xetal`, not copied (`../X_eTaL/docs/vendoring.md`) |
| 3 | ffi-macro | (done) `lib/Ffi.xtlm`, on `XETAL_PATH` via `xetal-x`; its expansion of hello equals `docs/ffi/Hello.xtl` exactly; ask E7 |
| 4 | facades | (done) all six facades as `ffi:b_ind<` signature lines (clock's `t_ime` kept by hand); types unchanged but `l:package`; every demo golden unchanged; errors now name the signature line |
| 5 | macros-release | (done) docs (ffi-macro.md as built, README, extension pages), status, asks, retrospective |

Saga 8 retrospective: macros extend the language here. X_eTaL f823212
brought `.xtlm`; X_eTaL stopped being copied into this repository (657
tracked files gone; `XETAL_COMMIT` and a clone); the binding macro is
about 60 lines of X_eTaL string work, and its expansion of hello
matched the hand-written golden exactly the first time it ran. All
six facades became one signature line per function with no type and
no demo output changing. Found on the way: `xetal type` decides
library-or-program before macros expand (E7, `l:package` as the
workaround); the browser store and the bridge test needed `Ffi.xtlm`
served too; error locations moved to the signature lines, which is
better. Not done: clock's `t_ime` (a function argument) has no kind.

## Saga 9 -- web

Started 2026-10-05: the launch was postponed, and the user said to
proceed. Plan A15 holds: axum stays inside the extension, the program
pulls each request and posts its reply.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | pages-fresh | (done) the gate fails when `pages/` is older than its sources (found when the published site still said X_eTaL is vendored) |
| 2 | web | (done) the web extension: axum on a background thread, a bounded request queue, next / reply, timeouts, loopback by default; Rust tests with a real client on loopback |
| 3 | xetal-v010 | (done; inserted: X_eTaL tagged v0.1.0 at 512b3ee) `XETAL_COMMIT` pinned there, every golden re-run; tagged v0.2.0 at 9dec588 (the user's yes; annotated, notes: built against X_eTaL v0.1.0; no GitHub Release) |
| 4 | live-page | (done) demos/live: Life as SVG, one generation per request (New board, Glider, Quit); `web-demo-live` drives it over loopback; `XETAL_WEB_PORT` for tests |
| 5 | todomvc | (done) demos/todomvc: TodoMVC with HTML forms, kept in SQLite; `wb:h_eader!` for the redirects; `web-demo-todomvc` drives add, toggle, filters, delete, a restart, clear |
| 6 | web-release | (done) recordings of both pages by headless Chrome (`videos/NAME.web`, a new kind in `scripts/videos.sh`), docs, parity, status, retrospective; the site checked online after the deploy |

Saga 9 retrospective: X_eTaL serves the web. The web extension keeps
axum and tokio inside a background thread and gives the program a
queue it pulls from, so no callback ever enters X_eTaL (plan A15 held
up); the queue bound, timeouts and loopback-only binding are tested
with a real client. Two demos: Life stepped per request and drawn as
SVG built in X_eTaL (`m_ap` over the live cells, joined), and TodoMVC
with forms, SQLite and redirects. Added on the way: `XETAL_WEB_PORT`
(tests run demos on a free port), `wb:h_eader!` (redirects), the gate's
stale-site check (the published site still said X_eTaL was vendored),
recordings by headless Chrome. X_eTaL v0.1.0 was pinned mid-saga (an
inserted step; hygienic macros changed one golden's text) and this
repository tagged v0.2.0 with the user's yes. Learned: guards return
from the function, so a reply-then-continue is `(reply) r_ight next`;
reducing an empty list of boxes needs a seed; headless Chrome lingers
after `--screenshot`, so the recorder stops it once the file exists.

## Saga 10 -- photo lab

Started 2026-10-07, after Saga 11 (the user's order). A photo is an
array: the image extension turns files into arrays and back, linalg
does the numerical work X_eTaL should not reinvent (SVD above all),
and the demo does the rest in X_eTaL.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | image | (done) the image extension: read PNG/JPEG into a height by width (by 3) Float array, write PNG, resize; confined paths; test images generated, not downloaded |
| 2 | linalg | (done) the linalg extension (nalgebra): solve, inverse, determinant, least squares, symmetric eigenvalues, SVD; small cases cross-checked in pure X_eTaL |
| 3 | photo-lab | (done) demos/photo-lab: a public-domain photo; filters and edges by rotation in X_eTaL, SVD compression at several ranks, PNGs out |
| 4 | photo-release | (done) the photo lab recorded (`videos/NAME.pics`, a new kind: a demo's pictures as frames), docs, catalog, status, retrospective; the site checked online |

Saga 10 retrospective: a photo is an array. image (the `image` crate,
PNG and JPEG) and linalg (nalgebra) are thin; the photo lab does its
work in X_eTaL: filters by the Life idiom of rotations, a color toning
by one inner product, and the SVD's rank-k pictures rebuilt by an
inner product -- under 3 seconds for a 240 by 246 photo. Found on the
way: reading through `f32` lost exactness, so levels are k / 255 in
double precision and pictures round-trip exactly; `r_ange` starts at
1 (a test ramp went past 255); `1 1 s_elect m` picks rows, not an
element; X_eTaL's mean must widen Booleans first. The photo is a
public-domain NASA picture fetched once with the http extension, the
same way the earthquake feed was. Next: the voxels saga
(docs/voxels.md), the user's order.

## Saga 11 -- fetch and analyze

Started 2026-10-05, before photo lab (the user: "earthquake feed first,
then photo lab"). The network is used only on request: tests fetch from
the web extension on loopback, the demo's golden reads a saved copy,
and only `just live-quakes` fetches the live feed.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | http | (done) the http extension: bounded GET (size, time, redirects), status and headers of the last response, a download to a confined file; tests against the web extension on loopback |
| 2 | digest | (done) the digest extension: SHA-256 and CRC-32 of text and of files (verifying fetched content) |
| 3 | quakes | (done) demos/quakes: the USGS M2.5+ week feed, a saved copy (with its SHA-256) for the golden, into SQLite; X_eTaL computes the magnitude histogram, the Gutenberg-Richter b-value (Aki, above the feed's 4.5 completeness), a map; SQL the largest and quakes per day; SVG pictures; `just live-quakes` fetches the live feed |
| 4 | fetch-release | (done) the report recorded (vhs), docs, catalog, parity, status, ask E8, retrospective; the site checked online |

Saga 11 retrospective: X_eTaL fetches and checks data. http (ureq,
bounded in size, time and redirects) and digest (SHA-256, CRC-32) are
small and tested without the network: http fetches from the web
extension's server on loopback, and the X_eTaL-level test from
`python3 -m http.server`. The earthquake report composes four
extensions (http to save the feed, digest to check it, sqlite to hold
and group it, X_eTaL to compute) and found a real effect to explain:
outside the US the feed lists quakes from about 4.5 up, so the
b-value is estimated above that (Aki: 1.16 from 114 quakes,
cross-checked in Python). Found on the way: the extension's
last-response state raced between two tests in one binary (the gate
caught it); a library named like its program collides on macOS (ask
E8); `c_eiling` wants a Float; ImageMagick's renderer drops
`[]P_ATH`'s polylines (the SVG is right). Next: photo lab (Saga 10),
the user's order.

## Saga 13 -- voxels

Started 2026-10-07 (the user: finish photo lab, then the voxel sagas).
The analysis is docs/voxels.md: chunks of 16 by 16 by 16 as X_eTaL
arrays, the exposed-face mask by six rotations, faces sent per chunk
change and kept and drawn by scene on the CPU. Built piece by piece,
each `voxels-*` demo shown before the next (the user's rule).

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | voxels-chunk | (done) `extensions/scene/demos/voxels-chunk.xtl` and the library `Voxels.xtl`: a 16-cube from a height field, layers, water; counts; slices as pictures; golden |
| 2 | voxels-faces | (done) the exposed-face mask (padded with neighbors), the face list (n by 5), counts for known shapes; the faces as wireframe in scene; golden, headless frames, recording |
| 3 | scene-faces | (done, generically: `sc:q_uads!` and `sc:f_og!`; X_eTaL turns faces into quads) scene: `f_aces!` (filled quads by id, flat colors by type and direction), a depth buffer, fog; Rust tests and headless frames |
| 4 | voxels-solid | (done) the chunk drawn solid, orbiting; golden frames, recording |
| 5 | voxels-world | (done; culling moved to voxels-walk, where a first-person camera makes it matter) 4 by 2 by 4 chunks from value noise, water, trees; each chunk by id; X_eTaL culls against the frustum |
| 6 | voxels-release | (done) docs/voxels.md updated (built so far, what changed), docs, status, retrospective; the site checked online |

Saga 13 retrospective: voxels work in X_eTaL. A chunk is an array; its
faces are six rotations compared with the mask, checked on shapes
with known answers; a world of 32 chunks comes from value noise made
by one linear-algebra expression per octave and meshes in 0.4 s;
scene draws 18,568 shaded quads in about 13 ms on the CPU. The
generic `sc:q_uads!` kept scene free of voxel knowledge. Found on the
way: `s_elect` takes its indices on the left and `m_od` divides its
left; values may not have an underline (`vx:colors`) and locals that
are functions must (`r_w`); a local named like a library value
clashes; `m_ap` goes over elements, so boxes of rows come from mapping
row numbers; color tables are 1-based with air first. Next: Saga 14,
the voxel game (walk, dig, light, Gem Hunt).

## Saga 14 -- voxel game

Started 2026-10-07 (the user: walking, fly-through, building, digging,
lighting, water flow; the design is docs/voxels.md, "The game"). Each
demo shown before the next.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | voxels-walk | (done; no pointer grab: drag or arrows to look, kinder to a user with many windows) scene: first-person camera, held keys and mouse motion (scripted for headless tests), pointer grab, near-plane clipping; X_eTaL: gravity, jumping, collision per axis, the chunks' frustum test; golden with scripted input, recording |
| 2 | xref-docs | (done; inserted, the user) doc comments per X_eTaL's convention (`##` documents, `###` sections, `## >>` examples) in every facade, library and demo; every export documented (a gate check); examples run (`xetal doc --test`); the cross-referenced doc site (`xetal doc --out`) in `pages/doc`, linked from the site |
| 3 | voxels-endless | (done; inserted, the user: "no edges, walls, or limits", a curved horizon) terrain from coordinate-hashed noise, chunks generated around the player and dropped behind, collision through the chunk table, fog at the loaded radius; scene: culling by bounding box, a curved horizon |
| 4 | voxels-fly | (done: F flies, level by heading, Space up, Shift down, blocks still stop you) flying; chunks generated as the player goes (one a frame from a queue); scene skips objects outside the view |
| 5 | smooth-streaming | (done; inserted, the user: "laggy at edges ... pauses noticeably") each column made over three frames (blocks, faces, sending), one column dropped a frame, masks as separate boxes, faster faces; the endless world and the player in a shared library (Endless.xtl); no frame of a flight over 20 ms of X_eTaL |
| 6 | xetal-pin | (done; inserted, the user: the newer doc site) X_eTaL d284a8c; libraries' private functions `h:` (`xetal migrate`); the doc site rebuilt (files grouped by directory); asks E7 and E8 landed |
| 7 | voxels-rubik | (done, with keys, undo and the scramble of step 8 already; inserted, the user: "a Rubik's cube from voxels ... solved ... a (valid) scrambled version ... rotate planes (correctly) via buttons ... undo back to solved") the cube as 54 stickers, each quarter turn a permutation computed from the geometry (tests: four turns are the identity, a turn and its inverse cancel); the solved cube as voxels in scene |
| 8 | tuples | (done; inserted, the user asked about tuples) X_eTaL's tuples (Saga 39, pinned) replace hand-packed state: the endless world's state, the cube's (colors, history), the player's ten numbers; goldens unchanged as the proof |
| 9 | rubik-turns | (done: voxels-rubik-turn, the user: "one plane of a Rubik's cube turned 1/4 revolution ... applied orthogonally to three planes as a precursor"; keys, undo, scramble were step 7) animated quarter turns | turns by keys, a history and undo to solved, reset, a valid scramble (random legal turns), animated turns |
| 10 | voxels-dig | (done; reordered 2026-10-08, the user: digging, water and light before the cube's controls) the ray-march pick over the masks; click digs, right-click places, 1-6 the hotbar; edits kept as rows (x y z block) the world makes every column with, an edited column (and a border neighbor) made again; scene: an overlay of rectangles (crosshair, hotbar, later buttons) and click events |
| 11 | fast-gate | (done; inserted, the user: the gate was slow) goldens, check-xetal-x and recordings on the release build of xetal-x; the extensions' golden suites side by side (scene's tests too, `tests/parallel`); X_eTaL's demos compared side by side; `just videos EXT NAME` records one; cargo test once. The gate: about 6.5 minutes warm (9 with rebuilds) to 87 s -- goldens 258 s to 13 s, check-xetal-x 97 s to 14 s; no golden changed |
| 12 | voxels-water | (done) water as a cellular automaton on its frontier (fall, else spread a level lower, 7 levels; sea and lakes as sources), reached cells as edits, a water mask per column, ticks paced; the user's showcase: a lake on a stepped hill's terrace, built as edits, that runs down the steps when the rim is dug; scene: translucent quads (alpha), water's sides against air; the controls shared as Play.xtl (water on the hotbar) |
| 13 | rubik-buttons | (done; the user: before light, six buttons, a quarter turn of U, R and F each way, conventional labels) voxels-rubik-buttons: six labeled buttons and keys, each press a quarter turn animated in 8 frames, presses queued (none lost), the turning button lit, undo animated, the turns shown; scene: `sc:l_abel!` (text in a built-in 5 by 7 font); the buttons and queue as RubikPlay.xtl |
| 14 | rubik-solve | (done; the user and the eigencube session's hand-off: Solve first) X_eTaL-libraries pinned (LIBRARIES_COMMIT a3cbba2, `just libraries`, work/libraries; Eigencube on XETAL_PATH for demos, goldens, recordings and docs); a golden that Rubik.xtl and Eigencube agree (names, each turn, 40 random lists by face colors, each undone; a wrong map fails it); voxels-rubik-solve: Scramble, Solve (hybrid 1: known move sequences in the later stages, said plainly), Back, Step, Play; recorded; the URL sent to the eigencube session |
| 15 | logo | (done; inserted, the user) the red X_eTaL logo, matching the favicon, as the site's and the README's logo (about 3 lines by 15 columns); the site's heading the logo and "X_eTaL Extensions" in the favicon's red |
| 16 | water-flow | (done; the user: the water was unrealistic) conserved water, 64 units a block, gravity first, half-difference spreading with momentum and drops, the sea the one source and sink; the user's test passes and is pinned: a lake breached drains its top layer (25 to 1.7 blocks) and stops at the breach's bottom; the trench dug deeper drains the next (25 to 2.1) |
| 17 | water-literate | (done; the user) `docs/literate/water.org`, Water that drains: runnable cups explaining the rules (half the difference; trading places), the code as checked listings, pictures, the lake test; run and exported with X_eTaL's own literate tools from the clone; published as the site's literate/, linked from the footer, the voxels-water demo and docs/voxel-water.md |
| 18 | voxels-light | (done) a lit world: sunlight by a column scan, lamplight from lamps (hotbar 8), spread 5 rounds; a face lit by the cell it faces; scene: per-quad sunlight and lamplight, `sc:d_aylight!`; N for night and day; checked on a tunnel; lighting a world setting, so the earlier demos are unchanged |
| 19 | voxels-game | (done) Gem Hunt: ten glowing gems (block 9) buried around the start as edits, the first four blocks down; finds from the world's newest edits; labels for gems, time, nearest gem; G gives up; end screen; left for later: slower stone, a sound, a high-score table |
| 20 | game-release | (done) every demo recorded and on the site (http/quakes-live excepted: it reads the live feed; quakes shows the saved one); the site checked online -- 141 files load, 27 live videos match their commits; docs and status brought up to date; this retrospective |

### Retrospective (2026-10-09)

The saga set out to show a voxel game built from X_eTaL arrays --
walking, flying, building, digging, lighting, water -- demo by demo,
and ended with Gem Hunt and, asked for on the way, a Rubik's cube of
voxels that solves itself. Twenty steps, nine of them inserted at the
user's request.

What held up:

- Arrays all the way: a column of the world is one 18 by 32 by 18
  array; faces are six shifts of it; light is a scan and rounds of the
  same shifts; water is a list of cells moved in passes. Each rule is a
  few lines of X_eTaL (Voxels.xtl, Endless.xtl).
- Small libraries over the demos: Voxels (the world's blocks, faces and
  light), Endless (the world that streams round the player, edits,
  water, light), Play (the hotbar, digging, placing, a frame), Rubik and
  RubikPlay (the cube and its buttons). A new demo is mostly a script.
- Every demo has a golden (headless, scripted input, frames pinned) and
  a recording; numbers are checked where they matter -- the cube's
  turns against a second model, the lake's level after each dig, the
  light along a tunnel.

What the user caught, and what changed because of it:

- The cube's turns looked random, then blinked: animated quarter turns,
  then whole frames only (a staging scene committed at each frame).
- The world paused at its edges: each column made over several frames.
- The water copied itself, wrapped terraces and never drained: water
  became an amount that is moved and never made (64 units a block),
  gravity first, half the difference at most, momentum and drops; the
  user's own test -- a lake drops a layer per area of water out, and
  stops at the breach until it is dug deeper -- is its golden.
- The gate took six to nine minutes: release builds, suites side by
  side, only the frames a golden checks saved (about a minute now).
- Goldens deleted work/ to start clean: they write over their own
  files in temporary directories now, and CLAUDE.md rule 18 says never
  to delete work/ or anything in it, nor anything else without asking.
- A commit went out with the gate failing (a commit chained after it):
  commits now go only when the gate has passed.

Numbers: a column made in three or four stages of about 12 ms (light
about 20 ms, down from 168 ms); the water's test drains 25 blocks to
1.72, then 25 to 2.11; the light along a tunnel 15 12 9 6 3.

Left for later: swimming in moving water (only below sea level now);
lamplight reaching more than a block into a neighboring column; slower
stone, a sound and a high-score table for Gem Hunt; X_eTaL asks E9
(types that vary from run to run) and E10 (a tuple pattern's hidden
value on the doc pages); the cube's solver searching known move
sequences in its later stages (Eigencube's hybrid mode, the only one
fast enough today).

## Saga 15 -- Blender

Started 2026-10-11 (the user: "use X_eTaL to create Blender3D scenes,
images, animations, eventually more advanced meshes, effects"). X_eTaL
writes the Python -- the outer launcher that runs Blender in the
background and the full bpy script Blender runs inside (the user chose
generated bpy code over data for a fixed script) -- and the `blender`
extension runs the launcher and reports what happened. Renderer: EEVEE
(the user's choice). Short term: animations and exportable 3D files.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | blender-ext | (done) the extension: write, run (python3 with XETAL_BLENDER, a timeout, the output in a log, exit and the tail back), read, files, blender, version; paths confined; Rust tests with a stand-in; demo hello: X_eTaL, python3, Blender, Python inside, a report back |
| 2 | bpy-gen | (done) lib/Bpy.xtl: the launcher, the scene's start, cubes as one mesh from X_eTaL arrays (bp:c_ubeMesh), labels, lights, an orbit camera on a looping pivot, EEVEE setup, stills, MP4 video, .glb/.obj/.blend exports, a report; goldens pin the script and run two cubes through Blender end to end |
| 3 | blender-cubes | (done) demos/cubes.xtl and Sizes.xtl: one, a hundred, a thousand cubes orbited, labeled, outlined (Freestyle), 10 s at 640 by 360; .glb/.obj/.blend; about five minutes; `just ext blender orbit` plays it; recording kind `.film` (a video the demo makes); quick golden end to end |
| 4 | blender-release | (done) the site checked online (153 files load; the blender videos match their commits); this retrospective; the tower-defense art asked for by X_eTaL-games added as steps 5 to 10 |
| 5 | bpy-shapes | (done) pieces (an empty its parts hang from), boxes, cylinders, cones, spheres, tori from Blender's builders, an octahedron and a lathe worked out in X_eTaL, emission, one piece to its .glb, triangles in the report; Freestyle given a line style (it had failed silently: the cubes video had no outlines); `bl:r_un!` counts the error lines in Blender's log |
| 6 | bpy-actions | (done) named keyframed actions (idle, walk, fire, hit) exported as glTF animation clips; checked by reading the .glb back |
| 7 | td-models | (done; groups for moving parts, `bp:m_esh`, `demos/Td.xtl`, `demos/td-models.xtl`, golden `blender-td-models`) the twelve tower-defense pieces -- arrow, cannon and frost towers at three levels, the runner, brute and shield creeps -- described in X_eTaL, written as bpy, exported by Blender as PIECE.glb (glTF 2.0, a tile 1 by 1, facing -Y, under 3000 triangles, flat PBR colors, emission) with their clips |
| 8 | game-assets | (done: `demos/game-assets.xtl`, `scripts/publish-td.sh`, `videos/game-assets.film` with a vhs intro, golden `blender-game-assets-quick`; published at pages/blender/td) the demo (the user: not playable, a recording of the run): `just demo blender game-assets` runs X_eTaL, python3, Blender and Python inside it to make the models, renders them (a lineup and each piece turning), and publishes the .glb files and manifest.toml (each file's SHA-256 by the digest extension, the license, the program and commit) at pages/blender/td/; its recording shows the X_eTaL and the renders; linked both ways with the game |
| 9 | gate-speed | (done; inserted 2026-10-12, the user: why is the gate slow? apply X_eTaL's speed-ups selectively) measured warm: Rust 44 s, goldens 38, xetal-x 15, pages and docs 13, web 9 (123 s in all); the slow runs overlapped Blender renders. Taken from X_eTaL: `scripts/check-busy.sh` (no Blender, trunk serve or other cargo) before the gate, check-quick and pages; each step timed, the slowest three listed; an affected gate by default (`scripts/affected.py`, its self-test in the gate: the changed Rust packages, the changed extensions and those whose programs use their libraries, everything for shared code) and `--full`; doc-tests only in the full gate; blender's goldens side by side. Not taken: pages in parts (7 s). Measured, left to the user: macOS scans a new test binary on its first launch, about 0.9 s here (X_eTaL saw 35 s); a Developer Tools exemption for the terminal removes it. Every script now puts the uv environment first and checks it (the user: no system Python, also not through a script run directly). |
| 10 | td-sheets | (done: `td:s_heets`, each sheet one animation render joined with numpy in Blender; the map at 30 degrees, the game's board, not the ask's 35; `bp:s_amples` for the quick golden) (after the .glb files, the ask's fallbacks) PIECE-turn.png (16 turntable frames, 4 by 4) and PIECE-map.png (8 isometric frames), transparent |
| 11 | blender-pipeline | (done 2026-10-15; reshaped by the user: arrays, shapes and stages, not code listings or small text; no Python written by hand or by the agent, only by the extension's libraries, deterministically) arrays to video: `lib/Video.xtl` (alias `vd:`) writes an animated scene from X_eTaL arrays -- groups of boxes, outlines, lines, words and grids with their spans, keys, tints, the camera's keys and captions -- as calls of a fixed player (`vd:head`); three videos from X_eTaL-gpu's Accel (pinned at `GPU_COMMIT`, on `XETAL_PATH` by scripts/libraries.sh): relu-softmax (tiny-net's z1 and z2), matmul-steps ([3 4] x [4 2]) and matmul-fly (512 x 512, a work-group and a work-item); two literate documents, docs/literate/relu-softmax.org and matmul.org, from the arrays to the MP4, block by block; JuliaMono pinned (`just font`); the literate index grouped by `#+CATEGORY:`, with X_eTaL's own; goldens blender-video-script and blender-explain-quick. The original idea, the model built in sync with highlighted X_eTaL and Python lines, was dropped: listings do not read in a video |
| 12 | cosy-logo | (added 2026-10-28, the user: the CoSy logo, its toothpaste letters as a 3D model that turns; a demo with links to CoSy and reva-fork) `demos/cosy.xtl` and `CosyLogo.xtl`: the letters' center lines are X_eTaL arrays traced from the logo, placed in meters; Blender makes round tubes (curves beveled round, spheres on the ends), fuses them (voxel remesh, smoothing), glossy magenta on yellow, turned once round, rendered with Cycles (Metal kernels unoptimized: 5.1.2 crashed optimizing them mid-render); `videos/cosy.film`; the catalog reads `## Link: URL TEXT` header lines; golden `blender-cosy-quick` |
| 13 | td-mesh | (done 2026-10-29: `bp:m_eshToml` and the `mesh_toml` helper in `bp:head`; `td:e_xport` writes it, `td:meshMost` 500; the manifest's `mesh-format` and each piece's `mesh`; the page links it; `tests/mesh-read.xtl` reads four back in X_eTaL inside golden `blender-game-assets-quick`) (optional in the ask) PIECE-mesh.toml: a low-poly mesh at rest as top-level lists of strings X_eTaL reads with `[]L_IST` -- vertices (x y z, Z up), faces (from 1), colors (#rrggbb a face, sRGB) -- at most 500 triangles: the cannons (612 to 1228) decimated by collapsing, repeated until they fit; clips muted so it is the rest pose |
| 14 | explain-kit | (done 2026-11-01: in `lib/Video.xtl` -- `vd:landscape` and `vd:shorts`, `vd:f_it` (the camera distance for a region to fill either), `vd:r_etime` (a scene's seconds to the video's: slow motion, time-lapse), `vd:g_lows` (glow strength keyed from data, each object at its own times), `vd:c_ards` (title cards), captions sized to the picture and wrapped to its width, `vd:c_ues` and `vd:s_rt` (the cue sheet as TOML, the subtitles); the report counts material keys; X_eTaL-fpga pinned at `FPGA_COMMIT` (work/fpga; Hex1000, Radix and Strings on `XETAL_PATH`); demo `hex-pc` (`PcWalk.xtl`: HEX1000's program counter through a ROM page in shift-register order, a video and a Short, cue sheet and .srt); golden `blender-hex-pc-quick`. 3D text for code was dropped: the user's rule of 2026-10-14, no listings, only a few large words) (added 2026-10-14, the user: animations for YouTube that show the process and the execution of X_eTaL on GPUs and an FPGA; narration added later) what the explainer videos need: 3D text for code, emissive materials driven by data, camera paths with time remapping (slow motion, time-lapse), title cards and captions in the scene, 1920 by 1080 at 30 fps and 1080 by 1920 Shorts, and a cue sheet per video (each scene's start, end and caption, also as .srt) to record narration against; the data read from X_eTaL-gpu and X_eTaL-fpga at pinned commits, never copied by hand |
| 15 | hex1000-run | (done 2026-11-01: `just ext blender hex-run` -- `scripts/hex1000-sim.sh` (the 9K board's Verilog from X_eTaL-fpga under iverilog, `demos/hex-run.tb.v`, into a VCD), `scripts/hex1000-browser.py` (the live browser calculator typed at in headless Chrome); `demos/Vcd.xtl` reads the VCD; `demos/HexRun.xtl` checks the line, the UART, Hex1000.xtl's replay against the circuit's registers at every clock (4971) and the display against `hx:c_alc` and the browser before writing a script, then keys every lamp from the waveform sampled once a frame; `Video.xtl` gained `vd:s_teps`, `vd:r_eadout`, `vd:p_icture`; golden `blender-hex-run-quick`) the HEX1000 execution: C0DE+BEEF= arrives over UART bit by bit, the key matrix, the program counter hopping through a ROM page in its shift-register order, A, RAM, the ALU and the status flag, the digits strobed out to a 3D calculator's display; driven by the simulation's VCD and the Hex1000.xtl trace, a cycle counter, slow motion on one addition; the render fails unless its final display is the evaluator's 17FCD; beside it the browser calculator (headless Chrome) |
| 16 | hex1000-build | (done 2026-11-02) the HEX1000 process (`just ext blender hex-build`): the pinned board built with Yosys, nextpnr and gowin_pack outside its clone; artifact hashes, cell identities and BELs in `work/hexbuild/evidence.json`; `HexBuild.xtl` flies LUTs/flip-flops to their actual placements and shows occupied wire tiles, then a bitstream entering a schematic Tang Nano 9K. Hand-lowered XIR is labeled. Counts come from the tools (this Yosys: 647 LUTs, 469 flip-flops, plus memories/carry/wide muxes; nextpnr packing: 1350 LUT/flip-flop cells), replacing the old estimate of 2828/791. Video and Short, cue sheet and subtitles; evidence-reader tests and a small two-shape scene regression |
| 17 | keys-leds-plan | (done 2026-11-03) queue Saga 16 for the physical Tang Nano 1K calculator; distinguish HEX1000-UART from HEX1000-keys-leds without replacing the pending GPU work |
| 18 | gpu-build | (done 2026-11-05) actual pinned GPU compiler and its own evaluator dependency built outside clean clones; root animation evaluator unchanged. Resolved Core, typed XIR, real OpenCL source/clang checks and three CPU oracle paths; 16 values, seven maps, two reductions, four kernels, eight global buffers and five eliminated intermediates. Saved M1/RTX profiles plus a matrix tiling example, with logical slots and historical-profile limits labeled. X_eTaL scene, 36-second landscape/Short, cues/SRT, six-stage previews, eight guard tests, pinned artifact snapshots and site recording; no OpenCL device execution or timing claims |
| 19 | gpu-run | (done RTX portion 2026-11-05) RTX execution: real emitted kernels and three complete OpenCL event traces; independent pinned runtime and CPU results agree. Preserve host/device clocks separately, event widths and gaps, setup and blocking transfer measurements. Four logical groups and a 256-slot reduction are algorithm diagrams; M1 memory panel architectural only. Landscape/Short, cues/SRT, evidence guards, scene regression and site recording |
| 20 | cycles-kit | (done 2026-11-13; inserted that day, the user: a high-quality ray-traced fly-through of a complex scene, a cyberpunk city -- puddle reflections, animated screens, smoke, shadows, moving vehicles, textures -- through the extension) `lib/Cycles.xtl` (`cy:`): a fixed player (`cy:head`) and one call a table, as Video.xtl; Cycles on the GPU when found; procedural materials (`cy:f_acade`, `cy:w_et`, `cy:s_creen`, `cy:n_eon`, `cy:s_urface`, and `cy:r_eel` for a video file); `cy:b_oxes`, `cy:s_ign`, `cy:m_odel`/`cy:p_arts`/`cy:f_leet`; `cy:l_amps`, `cy:s_pots`, `cy:f_og`, `cy:s_team`; `cy:f_ly` (a curve through the eyes, keyed every frame, depth of field); `cy:b_loom` (the compositor is a node group in 5.1); `cy:f_rames` (no frame rendered twice) and `cy:e_ncode` (Blender's sequencer, so no ffmpeg is needed). The player was written and tried as Python against Blender 5.1, then carried into the library a line a string. Goldens `blender-cycles-script`, `blender-cycles-tiny`. A prototype block rendered at 1280 by 720, 96 samples: about a minute a frame on the M1 Max |
| 21 | neon-city | (done 2026-11-13: `nc:seed`, `nc:r_and` (a hash in whole numbers, so every machine makes the same city), `nc:lots`, `nc:t_owers`, `nc:b_ands`, `nc:s_creens`, `nc:cars`, `nc:fliers`, the flight, `nc:s_cene`; `demos/city.xtl`, `demos/city-preview.xtl` and `just ext blender city-preview` (361 rough frames in 43 minutes); golden `blender-city-quick`. Learned: a function's name needs its underlined letter (`h:skins 0` is two values); a top-level name is defined once; in a library a comparison is pinned to Bool before arithmetic sees it, so masks are made whole numbers where they are defined (`1 * x > y`). Price of the film: a 1920 by 1080 frame at 96 samples takes about 2 minutes on the M1 Max, so 450 frames are about 15 hours) the city as arrays: `demos/city.xtl` and `demos/NeonCity.xtl` -- blocks, heights, setbacks, rooftop clutter, signs and screens, streets with puddles, steam, fog, ground and flying vehicles, the camera from the skyline down to the street; stills, a quick preview, one final frame timed |
| 22 | city-live | (done 2026-11-14; inserted, the user: "interactive city first, with WASM plus Three.js") a new extension, `three`: the scene's calls are JavaScript as well as Python, so a Three.js player (`web/static/player.js`) defining Cycles.xtl's functions draws the film's scene live; `th:s_how!` (the page), `th:p_age!` (a directory to serve); `extensions/three/web`, X_eTaL as WebAssembly building the city of a seed (`nc:c_ity`: NeonCity.xtl takes the seed as an argument), ride, fly, walk with collision; published at pages/three/live by the user's decision (rule 12's one live page). What it approximates against the film is on its page |
| 23 | city-screens | (done 2026-11-14: `cy:m_edia`, `cy:s_lides`, `cy:r_eel`; `media.toml`, `scripts/city-media.py`; the live player's slides are stills, its videos one decoder a material; Blender plays the same files; an animated WebP is not a texture a browser animates, so the two used were made videos) (the user, 2026-11-14: "Better live billboards/video-screens, showing actual animated gifs or webps") real moving pictures on the screens, live and in the film |
| 24 | city-site | (the user, 2026-11-14: where is the link? a section with a video on the catalog, a link from the README; how do the three city sections relate?) a featured block first on the catalog (`## Feature:` in a demo's header), the README's headline link and animated thumbnail; recordings for blender/city (stills) and blender/city-preview (the rough flight of 2026-11-13); the three sections titled and linked to each other |
| 25 | neon-city-render | (SHELVED by the user, 2026-11-14: no GPU hours for a fly-through that is not interactive when the live city can be recorded in minutes) the final ray-traced film is not rendered; Blender keeps four stills and the rough preview as the comparison. If asked for again: `cy:f_rames` takes a range and renders no frame twice, about 2 minutes a 1080p frame at 96 samples on an M1 Max, to split across machines |
| 26 | snowflow-study | (done 2026-11-14; meta; the user, 2026-11-13: "we want to be able to do this in X_eTaL instead of hand coding", of https://github.com/Noniv/snowflow_demo) the reference read in its source, not its README; the user then pointed at https://github.com/softwarewrighter/snowflow_demo-fork, which already is the snow world in X_eTaL (23 libraries, a Rust and WebGPU host, five spells, live). Decided with the user: this repository supports the fork and builds no snow demo of its own; steps 27 and 28 rescoped to the typed array path the fork asks for; ask E12 written, E1 given the fork's workload. See "The snowflow study" below |
| 27 | xetal-refresh | (done 2026-11-15; inserted, the user: "can we move the version of X_eTaL forward to October 30th or newer?", then "check the latest") X_eTaL 8c49bd8 (from d284a8c of 2026-10-08), X_eTaL-libraries 9132a1c. `xetal-x` on the command line as a library, `xetal-command` (E3 landed). M1, a name is bound once, broke 890 lines in 83 programs; fixed without a `!` variable (the user: is there a better fix than a workaround?): a text grown line by line is one expression across lines with what it uses stated first, steps applied to their own result are one composition (the water's five steps are one line), an effect result nothing reads is `_ :=`, and 137 values got the names of what they hold; every program-output golden unchanged. 25 error goldens rebased: they now show the calling line (E5 landed). The HEX1000 models, written for d284a8c, reviewed under the new evaluator (their two goldens unchanged) and the pair recorded in `HEX1000_REVIEWED`, which `scripts/hex1000.sh` now reads. Asks swept; E13 added |
| 28 | board-player | (done 2026-11-15; inserted, the user: "look at ../../sw-fun/evolving-game/docs/xetal-extensions-asks.md") that repository's ask of this one: a board player for the three extension. `web/static/board.js`, beside the city film's player, draws four more calls the same way (text that names no renderer; x east, z south, y up, in tiles): `view`, `camera` (no perspective: a board point is drawn where the game's isometric picture maps it, checked by laying a headless picture of games/walk's scene over its SVG), `tiles` (a kind in one instanced call, a column from the ground to its top) and `piece` (`models/NAME.glb`, its clip at a time, moved to where it will be over dt seconds; a plain shape until the model has come or when there is none). A scene shown again changes the board in place (a tiles line of the same text is kept; pieces matched by model and order); a click is given back in the view's units. `live.js` chooses the player by the scene's first call; `th:p_age!` writes 19 files (board.js, Three.js 0.170.0's GLTFLoader and BufferGeometryUtils). Golden `three-board`; the facade has no writers for these calls (the game's view library writes them) |
| 29 | board-tile-models | (done 2026-11-16; inserted, the user: "go", of evolving-game's nine new asks, a step each in the order agreed: tiles from models, light, terrain, water, the page shell, the walking camera, particles, the two Bpy.xtl asks) `tiles(kind, color, nums, model)`: a kind drawn with `models/NAME.glb` instanced at each tile, on a column to its base; rows `x z y`, `x z y base` or `x z y base hx hz`; the column alone until the model has come and where there is none. Tried on the game's ground, water, bridge, wall and gate pieces |
| 30 | board-modules | (done 2026-11-16; inserted, the user: do the game's asks in parallel, subagents in git worktrees, and merge) the board player split so lanes do not collide: `board.js` a core (view, camera, tiles, pieces) and modules in `web/static/board/` (light, terrain, water, particles, eye), each a group of calls kept by their line or run each scene, with hooks round a scene, a frame, a size and the end; `th:p_age!` writes 24 files; the same picture as before. Each lane then lands as its own step, inserted when it is merged |
| 31 | board-eye | (done 2026-11-16; inserted; the eye lane, merged from its worktree) evolving-game's ask, a camera that walks: `eye(place, way, lens[, dt])` in `board/eye.js`, a view with perspective (lens in degrees) that glides between ticks, and `onInput`, the keys held and the pointer's movement handed to the page 20 times a second (the program moves the eye, the player only looks); `onPoint` is not called through an eye. Checked headlessly with made-up events; a real locked pointer is untried |
| 32 | board-terrain | (done 2026-11-16; inserted; the terrain lane, merged from its worktree) evolving-game's ask: `terrain(name, corners, triangles, colors)`, a lit, shadowed mesh the program worked out (triangles counted from 1), and `ground(name, textureA, textureB, blend)`, two named textures blended a corner: `textures/NAME.jpg` or one of six the player makes (grass, snow, dirt, stone, sand, mud), tiled in world space; a changed line of the same size is written over the old buffers. `ints`. About 2 ms a frame at 10 000 triangles on an M1 Max; integrated graphics unmeasured |
| 33 | board-light | (done 2026-11-16; inserted; the light lane, merged from its worktree) evolving-game's ask: `sun(direction, color, strength)` casting shadows (one 2048 map, fitted to the view), `sky(top, horizon, strength)`, `fog(color, density)` (under the flat camera measured from the front of the picture), AgX tone mapping and screen-space ambient occlusion on by default (`occlusion: false` is the cheap way); tile columns are lit, not baked shades, so every board picture changed. 2.8 ms a frame against 1.2 on an M1 Max; integrated graphics unmeasured |
| 34 | board-water | (done 2026-11-16; inserted; the water lane, merged from its worktree) evolving-game's ask: `water(corners, triangles, flow, color)`, triangles counted from 1 as terrain's: ripples along the flow from the board's clock, the sky's colors mirrored by a fresnel term, foam where it meets anything solid from a small map drawn from straight above each frame (the same with and without perspective) |
| 35 | board-particles | (done 2026-11-16; inserted; the particles lane, merged from its worktree) evolving-game's ask: `particles(kind, place, rate, wind, seed)`, smoke, dust, splash, fire, embers: a particle's whole life a function of the board's clock, the seed and its number (nothing stepped; stills are the same picture every time), emitters matched by kind and seed so a moved one does not pop, one instanced draw call, 600 alive an emitter and 20000 in all |
| 36 | game-shell | (done 2026-11-16; inserted; the shell lane, merged from its worktree) evolving-game's ask, a page shell for a game: `xetal-ext-shell`'s `play` (`Files`, `Game::start`, `event`, `stop`, what it printed and the picture it showed since last asked, errors and a runaway limit as values, extensions linked as `run` links them) and `page` (`Page`, `game_page!` exporting the handful of functions a page calls), and `web/static/game.js` (a fixed tick that catches up without spiraling, keys and clicks as event lines the page names, each picture's scene to the board, the flat picture where there is no WebGL). 12 native tests; tried end to end in headless Chrome from a page outside the repository |
| 37 | render-farm | (done 2026-11-16; inserted; the user: scripts to divide renders, baking and animation between three Arch machines with graphics cards, each with this repository and Claude, working by its host name) a render farm with no machine in charge: `farm/hosts.toml` (large12, beast48, big72; queenbee off) and `farm/jobs.toml`, and `scripts/farm.py`, which on any machine works out the same division (frames in consecutive runs, items dealt, both in proportion to speed; a job may ask for video memory) and does its own share by host name: check, plan, run (only what is left), status, collect, encode, bench, `--as`, `--only`. Blender's side in `extensions/blender/tools` (`farm-range.py`: a scene's own rendering lines left out, a range, a still or the encoding done; `farm-bench.py`). First jobs: the neon city's film (450 frames at 1920 by 1080) and four stills. `docs/farm.md`. Tried on one Mac pretending to be each machine; Linux and `collect` between machines are untried |
| 38 | bpy-look | (done 2026-11-16; inserted; the bpy lane, merged from its worktree: three commits) evolving-game's two Bpy asks. Materials: `bp:t_exture` (stone, wood, weave, grass, thatch, snow from shader nodes, tileable, baked by Cycles to base color, roughness and normals packed in the `.glb`), `bp:b_evel`, `bp:p_aint`, `bp:e_xportLook`. Figures: `bp:a_rmature`, `bp:b_ind`, `bp:p_ose` (a glTF skin and clips on bones). Cloth: `bp:g_ridMesh`, `bp:c_loth`, `bp:w_ave` (simulated, kept as morph targets and a looping clip). `bp:c_ontents` reads a file back. A textured beveled wall (54 KB), a walking figure (96 KB) and a waving banner (43 KB) made by Blender 5.1.2 and drawn by the board player; five goldens (29 for the extension). Only a walking person rigged; one kind of cloth tried |
| 39 | board-beyond | (done 2026-11-16; inserted, the user: the walking view 'shows a square ... a tile floating in space') `beyond(y, texture, color[, rectangle])` in `board/terrain.js`: ground to the horizon at a height, a named ground texture tinted, one square kept round the eye in steps of the texture's repeat, taking shadows and fog; a rectangle left out where the program's own terrain is, so its valleys and river bed are not covered |
| 40 | board-unknown-calls | (done 2026-11-17; inserted, a bug in evolving-game's asks) a scene's call the board player does not know is skipped and counted (`count().unknown`, on the page's status line) and every other line drawn, so a scene written for a newer player is drawn by an older one; before, the unknown name threw and nothing of the scene was shown |
| 41 | winter-planet | (done 2026-11-17: `crates/xetal-ext-values`, seven tests against the real evaluator, built for wasm32; a 65536 by 3 Float array out and back in about 1.5 ms typed against 120 to 150 ms as text; rescoped 2026-11-14 to typed-values; the slug is kept, a saga step is not renamed mid-saga) a shared crate the fork can pin: checked conversion between the evaluator's values and ABI V1 values in both directions with no text in between, for native and wasm32; the fork's workload as the test (an N by 3 Float and a T by 3 Int array as one mesh, malformed shapes and non-finite numbers refused with the caller named, an explicit f64 to f32 policy); measured against the text bridge (`work/bridge-bench.xtl` is the start). No snow demo and no Blender film here |
| 42 | cell-plan | (done 2026-11-24; inserted, meta, the user: a programmable robot cell assembling circuits in 3D, driven by an agent over MCP) docs/cell-design.md and Saga 17, queued at `.agentrail-queue/assembly-cell/` (14 steps); no code |
| 43 | winter-planet-render | (rescoped 2026-11-14 to typed-values-use; done 2026-12-12) the proof in this repository and the hand-over: the three extension's live city gives its 26 large tables (boxes, lamps, fleets) to the player typed through the crate (`boxed`, the page's `run_keeping` with the evaluator's output hook) and its calls refer to them by number (`nc:t_ables`, `nc:c_ityTables`; Cycles.xtl's `b_oxesBy`, `l_ampsBy`, `f_leetBy`, `r_ows`, `l_ampRows`); the text city unchanged byte for byte. Build time in headless Chrome 120 ms to 106 ms (`just ext three build-time`); shots identical; the page test checks the tables against the text city's numbers. docs/abi-v1.md and docs/bridge.md say what is typed and what is still text until E1; the fork's acceptance list below |
| 44 | gpu-run-m1 | (inserted 2026-11-05; done 2026-12-28) fresh M1 Max event and transfer measurements on the same artifacts, then update the execution media. Done with the user's M1 Max trace (run there, ~/m1max.json: strict order in 3 of 3 trials) and, by the user's choice, an M1 Ultra series here (12 fresh-process runs, 36 trials, all kept): Apple's driver ran the independent chains side by side in 2 of them, so the Ultra is checked by data dependencies (gpu-run.py, the observer unchanged so the RTX evidence keeps its hash) and the overlap is shown, not hidden. Video 36 to 44 s; no zero-copy claim, separate device clocks |
| 45 | explain-release | the goal of steps 11, 14 to 16, 18 to 20 (the user, 2026-10-14): X_eTaL driving a GPU, an FPGA and Blender, shown for a blog post and possibly a narrated YouTube video later. A 60 s trailer (one X_eTaL program, three targets), the blog's media (stills, short loops), YouTube masters and Shorts with their cue sheets, the recordings on the site, the extension's page, the retrospective |
| 46 | xetal-x-args-text | (done 2026-12-02, added and closed against its commit) xetal-x stops on a command-line word that is not UTF-8 (X_eTaL QD10) |
| 47 | xetal-repin-c8b09e7 | (done 2026-12-11; added between steps, X_eTaL-graphics' request: it pins X_eTaL c8b09e7 and builds on this repository's SDK and loader) X_eTaL c8b09e7 (from bcdd353, 193 commits): xetal-ext-values converts `Value::View` (what `d_rop` and `t_ake` give) as the vector of its items; xetal-x gives a bare script its words as `[]ARGS` and passes `--events` to `Drawing::new`; M6 (locals in functions) swept with X_eTaL's lints; asks E11 landed, E14 open again |
| 51 | xetal-repin-23c71ea | (done 2026-12-28; added between steps, the user's request: the newest X_eTaL) X_eTaL 23c71ea (from c8b09e7, 113 commits; X_eTaL-demos pins it): xetal-ext-values crosses a Byte (T12), scalar or array, as the Int it holds; `Machine::hooks` takes the watch (D247) as a third argument, `None` in its three callers here; every .xtl here types and lints as before. E14 missed twice more (docs/xetal-asks.md) |
| 52 | xetal-repin-d136067 | (done 2026-12-31; added between steps, the user's request: the newest X_eTaL, so that evolving-game can move its pins) X_eTaL d136067 (from 23c71ea, 2 commits): a function holds the frame of its own name weakly (D264, evolving-game's ask EG3), so a named local function no longer keeps every call's arguments and locals; a new lint, `mutable-holds-function`, with no finding in any .xtl here; no Rust change here, lock files gain xetal-held. Pushed without the full gate (the user: skip it; beast48's graphics driver was hung, so no Blender golden ran there): the Blender goldens, the HEX1000 pair d284a8cb d136067 and `just pages` wait for a machine with a GPU |
| 53 | xetal-repin-b5587e34 | (done 2026-12-31; added between steps, evolving-game's agent's request relayed by the user, so that it can move its pins) X_eTaL b5587e3 (from d136067, 6 commits): D265, a data file's path is found beside the program in more cases (evolving-game's ask EG5); D266, `[]ENV`; D267, `XETAL_INCLUDE` search roots (MC25). X_eTaL-libraries eba7cf4 (from 9132a1c): the vizforge asks, its own d136067 bump, the Bqn reader. No Rust change here; `just warnings` clean, every Rust test passes. Pushed while the full gate still ran (evolving-game blocked on the pins); the gate's result, the HEX1000 pair d284a8cb b5587e34 (keys-build unchanged; keys-leds waited on iverilog, installed by the user on large12) and `just pages` follow |
| 60 | xetal-repin-e1570044 | (done 2026-12-31; added between steps, X_eTaL-VizForge's ask VE7, the user's word) X_eTaL e157004 (from b5587e3, 3 commits, its PR 247): D268, `xetal_command::set_library_path`, a host gives the directories of its own libraries in the process (VizForge's ask VX1; `docs/hosts.md` names it), and a `[lints]` table in every manifest (VX2). No Rust change here: `Cargo.lock` gains `xetal-lookup` under `xetal-command`; the build and clippy are clean with no edit. `scripts/link-xetal.sh` accepts a host's clone at e1570044. The gate as before the move (the blender goldens and cell's `cell-models` want Blender). The HEX1000 pair d284a8cb e1570044 is not in `HEX1000_REVIEWED`: its review runs the keys goldens with Blender, which the lane's container lacks, so `just pages` stops there and the site still names b5587e3 until the pair is reviewed |

Steps 12 to 19 were added with their numbers before the insertions of
blender-pipeline and cosy-logo; their slugs, not the numbers in their
prompts, match the rows above.

### The Apple M3 Pro (planned 2026-12-02, not yet run)

The user is adding an M3 Pro, the first Apple GPU with ray-tracing
hardware. Here it is a farm machine like `max` and `super`: Cycles
uses the hardware through its MetalRT option with no change to
`lib/Cycles.xtl`; docs/farm.md ("An Apple M3 Pro") says how it joins
the farm and what to measure (`just farm bench` with MetalRT on and
off, beside the M1 Max's and the M1 Ultra's). If Cycles' report should
say whether MetalRT was used, that is a step of its own here, made on
the M3 Pro where it can be checked. The X_eTaL ray tracer that runs
without Blender is X_eTaL-gpu's, and its M3 Pro plan is there
(`docs/apple-m3-pro.md`, Saga 13).

### The snowflow study (step 26, 2026-11-14)

Two repositories were read at fixed commits: the reference,
Noniv/snowflow_demo 5450397 (MIT, one commit, 94 source files: about
11,900 lines of JavaScript and 7,500 of WGSL on Babylon.js), and the user's
port, softwarewrighter/snowflow_demo-fork 94d75da (2026-11-14).

What the reference is, by its code:

| Part | How it is written | As an array program |
| ---- | ----------------- | ------------------- |
| The landform (`lib/noise.wgsl`, `lib/terrain.wgsl`) | gradient noise with analytic derivatives, derivative-damped sums of octaves, every layer rotated and stretched about one wind bearing, baked once to a 4096 square texture and read back so the character stands on the drawn ground | a pure function of an (x, z) grid: element-wise arithmetic, floor, a hash; X_eTaL says this today (the fork's SnowTerrain.xtl does, more simply) |
| Deformable snow (`deformSim.fragment.wgsl`, 242 lines) | one pass a frame over a 2048 square, four-channel half-float state: scroll, relax (a five-point stencil, an upwind pull, a slump, decay), splat up to N brushes, clamp; addressed round a torus so nothing is copied when the player moves | a stencil over a state array plus an outer product of cells with brushes; rotate (`o_-`) and arithmetic say it; the cost is the count, 4.2 million cells a frame |
| The clipmap (`clipmapMesh.js`, `lib/clipmap.wgsl`) | 8 rings of 161 by 161 vertices holding only (i, level, j); the vertex shader snaps each ring to twice its spacing and blends its outer band onto the next coarser grid | index arithmetic over three small integer arrays; the placing must run for every vertex every frame, so it is a kernel too |
| The snow material, sky, shadows, post chain (most of the 7,500 lines of WGSL) | per-pixel shading: normals at several scales, back-scatter, glints, three shadow cascades, a Nishita sky, TAA, bloom, light shafts | per-pixel functions with texture reads and screen-space derivatives: a graphics-stage contract X_eTaL-gpu does not have |
| The character, cloth, wake, five spells (about 7,400 lines of JavaScript) | procedural meshes, inverse kinematics, a swept ribbon, timelines | small arrays and timelines: the fork has ported all five spells to X_eTaL |

What the fork has: X_eTaL libraries own terrain, footfalls, sounds,
wind aging and the five spells (App.xtl and Spells.xtl compose them);
Rust owns wgpu, input, audio and navigation; it is live on Pages. Its
own queue holds the deformable snow layer, compaction, weather, sky,
then a browser GPU saga (XIR to WGSL).

The distance between the two is one of count, not of expression. The
fork's terrain is a 17 by 17 vertex chunk at 2 m, 25 chunks resident
(about 7,000 vertices), rebuilt by the evaluator on the main thread:
16 ms for one cut, 39 ms with eight kept (its docs/evidence/sweep.json).
The reference touches 4.2 million state cells and 207,000 vertices
every frame on the GPU. Measured here at X_eTaL d284a8c on the M1 Max:
one relaxation step over a 2048 square Float array (four rotates, an
add, a scale) takes 1.1 s in the evaluator, about 65 frames at 60 a
second; a 256 square takes about 10 ms (too
short to time well from the command line). So the same X_eTaL text must
run as a GPU kernel. That is ask E12, and it belongs to X_eTaL-gpu and
the fork's third saga, not to an extension.

Decided with the user (2026-11-14, "Support the fork"):

- "Do this in X_eTaL" means the fork. This repository builds no snow
  demo, no second renderer in the three extension and no Blender film
  of snow.
- What this repository owes it is the boundary. The fork reads typed
  values out of the evaluator with an adapter of its own that depends
  on the pinned runtime's representation, because the bridge here is
  text only (A6) and E1 has not landed. ABI V1 already carries dense
  Int and Float arrays (A3); what is missing is a shared, checked path
  from the evaluator's values to ABI values. Steps 41 and 43 (winter-planet, winter-planet-render) build
  that and prove it on the live city.
- Not taken: the reference's shaders as hand-written WGSL behind an
  extension (that is hand coding again), and the web extension as a
  route (it serves pages; it draws nothing).

The hand-over (step 43, 2026-12-12). The fork may pin this repository
at the commit that closes step 43 (agentrail records it), with X_eTaL
c8b09e7. Against its Integration acceptance (its docs/xetal-asks.md):

| Item | Here |
| ---- | ---- |
| 1. typed arguments and results registered with the host and the type checker | waits for E1: a facade's call is text, and the type checker sees only its X_eTaL type |
| 2. dense values through the ABI, IDs not encoded as Floats | met on the host's path: `to_abi` and `boxed` keep Int as Int and Float as Float (a mixed array is refused, never converted); the city's tables are all Float |
| 3. f64 to f32 explicitly, under the application's policy | in the crate since step 41 (`f32s`, `Narrow::Exact` or `Rounded`); the city keeps `f64` so its numbers are the text's |
| 4. transport shared, geometry policy in the application; typed against `ext:` for the same program | met: `boxed` (the crate) and `run_keeping` (the page shell) are shared, the city's layout stays in NeonCity.xtl; the same city typed and as text, compared number for number (the page test) and timed (120 against 106 ms) |
| 5. caller spans and resource errors; native and browser runs, reset, bounded transfers | partly: errors name the caller (`nc:t_ables: box 3: ...`), run natively (tests) and in headless Chrome, the page's tables cleared after each scene, transfers within ABI V1's bound; an X_eTaL caller's span waits for E1 |

### Retrospective, steps 1 to 4 (2026-10-11)

X_eTaL now drives Blender end to end: a program writes the Python (the
launcher and the bpy script), the extension runs it with a timeout and
reads back what was made, and Blender renders and exports. The size
comparison -- one cube, a hundred, a thousand -- is X_eTaL arrays (every
corner and face) written into the script, rendered as a looping orbit
with outlines, and exported as glTF, OBJ and .blend.

- The API was probed before it was written for (Blender 5.1 renamed
  EEVEE back to BLENDER_EEVEE and moved video to media_type), so the
  generated Python ran first time but for one quoting slip.
- Every run in a test is real Blender, in a temporary directory; the
  scripts are pinned as text, the scenes checked by Blender's own
  report (vertices, faces, objects) and the files it writes.
- Rendering takes time (about five minutes with outlines), so the site
  shows Blender's own video (a new recording kind, `.film`), the gate
  renders four tiny frames, and `just ext blender orbit` plays the
  video already made.
- A flaky test found by the gate: two runs at once shared a temporary
  name.


## Saga 16 -- HEX1000-keys-leds videos

Requested 2026-11-03: make execution and build-process videos for
`../../hardwarewrighter/hex1000`, the physical Tang Nano 1K calculator:
a 4x4 hexadecimal keypad, four operator buttons and an eight-digit
MAX7219 LED display. The source checkout was clean at
`b7148fea99121e60f4f58151682dce96cbbfa5be` when planned. Confirm and
pin that project independently when implementation starts; its physical
front panel is different from the 9K UART wrapper in `FPGA_COMMIT`.

Public video families:

- **HEX1000-UART**: the existing Tang Nano 9K execution/build videos.
- **HEX1000-keys-leds**: the new Tang Nano 1K keypad/display videos.
- The program-counter explainer remains shared HEX1000 material.

The naming change is the first implementation step. Preserve existing `hex-run`
and `hex-build` commands, asset paths and site anchors. New demo slugs
are `hex-keys-leds-run` and `hex-keys-leds-build`.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | uart-names | (done 2026-11-03) HEX1000-UART titles, cue sheets, docs and site headings; static opening cards rendered again and joined to checked footage, with frame counts/resolutions verified and original inputs retained; existing URLs and commands preserved; separate HEX1000-keys-leds family documented |
| 2 | keys-leds-evidence | (done 2026-11-04) independent `HEX1000_COMMIT` b7148fe, clean `work/hex1000` and transitive Strings clone; full TXS/OE calculator with explicit row polarity and machine BUFG; 1100 Front model clocks and full board simulations at row counts 4/256; 772 LUTs, 289 flip-flops, 174 ALUs, 2 block RAMs; router reports 16 IOB plus four TBUF (20 distinct pad BELs, clarified in step 4); both routed clocks pass; 679890-byte bitstream, hashes/tool fingerprints/cell identities/routes/timing/limitations retained outside clones; eight negative/verification tests; no hardware access |
| 3 | keys-leds-run | (done 2026-11-04) external contacts drive the complete production-timing board; all 221161 active clocks agree with Hex1000/Front, and 6143 MAX7219 words independently decode DEADBEEF, 17FCD and clear. X_eTaL chooses the waveform-driven scene and explicit time map; 36-second landscape and Short, cues/SRT, six two-shape preview stages, serial guard tests and site recording. E11 bounded-chunk replay workaround documented |
| 4 | keys-leds-build | (done 2026-11-04) full physical calculator build evidence verified against pins, source/artifact hashes, router counts/timing and packed file size; 1382 BEL identities, 1422 routed nets and 206 wire tiles. Six resource classes, 20 pad BELs (16 IOB plus four TBUF), both clocks and divider-feedback warning; hand-written lowering/controller labeled; schematic 1K, keypad, operators, TXS0108E and MAX7219. 32-second landscape/Short, cues/SRT, six-stage two-shape previews, seven guard tests and a small scene fixture; site recording |
| 5 | keys-leds-release | (done 2026-11-05) audit all four landscape/Short pairs, recordings, cues and SRT with frame counts, hashes, headings, site copies and critical-stage samples; regenerate missing UART execution exports from pinned simulation and fresh headless browser check; preserve public URLs, update docs/status/recordings, full gate and deployed-video verification |
| 6 | linux-release-gate | (unplanned release-gate repairs, done 2026-11-05) independent loopback HTTP test fixture avoids linking the Web extension's duplicate ABI entry symbol; relative SVG diagnostic paths replace checkout-specific macOS baselines; preserve dynamic exports and numerical coverage, then repeat the full gate |

Retrospective: the physical 1K project required its own pin, Front model,
production key timing and MAX7219 decoder; the UART wrapper was not an
adequate substitute. Every active execution clock agrees with Hex1000
and Front, and display bytes are decoded independently. Build pictures
retain actual BEL identities and routed tile footprints. The router's
IOB and TBUF categories required separate accounting to identify all 20
physical pad BELs. E11 forced a bounded-chunk replay rather than copying
the large trace at every scalar selection. The release audit also
caught missing older UART masters despite an intact site recording;
the full render repaired those exports rather than enlarging a site
copy. Both families now have reproducible commands, distinct titles,
both video shapes and narration artifacts. Hardware observations remain
historical; no FPGA was detected or written during this work.
The older UART recipes also inherited a 15-minute native timeout,
shorter than a full render on this machine. Their one-hour default
and an execution failure guard make future regeneration reliable.
The audit corrected the spelling checker's false positive for the
American word programmed, with explicit self-test coverage.
The full gate also exposed duplicate ABI symbols when HTTP tests linked
the Web extension's rlib on Linux. An independent loopback fixture keeps
the client tests real while preserving all dynamic extension exports.
Two SVG regressions also embedded absolute macOS checkout paths; their
relative output directories make the diagnostics portable without
changing numerical baselines.

Every animated value comes from evidence and X_eTaL scene arrays, using
the existing Video/Bpy kit. Use the complete calculator, not the
peripheral-free self-test or UART wrapper. Keep historical physical
observations distinct from new simulation checks; full physical key
coverage and a separate cold boot were still unrecorded upstream.
Use documented geometry or label the assembly schematic. Build and
pack bitstreams without loading SRAM or programming flash.

The executable saga is tracked separately at
`.agentrail-queue/hex1000-keys-leds/.agentrail/`; the current Blender
saga retains its GPU steps. From this repository root, inspect the
1K video work with:

```sh
agentrail --saga .agentrail-queue/hex1000-keys-leds next
```

When working this saga, use that same `--saga` argument for begin,
complete and other state commands. Keep source changes and both saga
records committed in this repository; do not hand-edit or delete the
queued record. The planning session does not render or rename videos.

## Saga 17 -- the assembly cell

Requested 2026-11-24 (the user): a programmable robot, virtual first,
that assembles electronic circuits in 3D from the center outward --
no layers, no multilayer board: arms hold two parts so two contacts
touch, another arm solders (preferred: semiconductors and chips take
transients badly) or spot welds (passives, grounded leads), another
feeds solder or clips a heatsink, so lead-free heat neither damages a
part nor melts a neighbor joint. Through-hole parts first (DIPs,
transistors, leaded parts), then SMD joined by spools of ever finer
solid wire, air cooled by spacing; PCBs only as subassemblies (ground
planes, high current). Feedback by a simulated USB microscope, stereo
perhaps, that pans, zooms and turns, or the work turns to it. The
immediate ask: an interactive 3D environment, semi-authentic and
respecting physics, where an LLM agent gives every movement and
operation as commands (perhaps over MCP) and a user watches the
circuit built step by step, like a slicer's preview of a printer's
moves; 3D models animated through an API, as in ../console-3D.

The design is docs/cell-design.md. Decisions taken in planning,
accepted by the user on 2026-11-24 ("ok for now"), C8 revised and
C10, C11 added that day; C12 and C13 the user's requests later that day,
C14 a layout change made in step 6, C15 the user's request later still,
C16 and C17 others during step 12, C18 during step 14, C19 during step 20, C20 during step 23, C21 during step 24, C22 and C23 during step 28, the blinker; C24 during step 34, C25 when the user asked for cameras during step 34, C26 when the user asked to power and measure the circuit during step 36, C27 and C28 when the user asked for a 2D mode and its layers after step 37 (tape, enameled traces, the rig's 2D shapes on putty added the same day), C29 the case (the table keeps C11 last for history):

| # | Decision | Why |
| - | -------- | --- |
| C1 | A new extension, `cell` (`ce:`): the simulator in Rust is the one authority on state; X_eTaL plans and describes; Three.js and Blender only draw | physics wants speed and determinism; planning is arrays; the players already exist |
| C2 | Arms are kinematic (position controlled, speed and acceleration limited), not dynamic | real arms are; dynamics would cost much and change no plan |
| C3 | One command table is the source of the parser, the MCP schemas and the docs | a command added appears everywhere at once |
| C4 | A command that cannot start is refused and changes nothing; one that collides stops there; `dry=1` and `rewind` are the simulation's privileges | an agent must be able to try safely and see real failures |
| C5 | The rig file Blender exports is the file the simulator reads | one source for shape and kinematics (console-3D's mechanism.json) |
| C6 | A third player in the three extension, chosen by the scene's first call `cell`, with `window.cell` | as the board player came beside the city's |
| C7 | MCP by `rmcp` in its own binary, serving the page on 8470 | live viewing of an agent's session; the image tool needs a page |
| C8 | Interactive first, and videos too (the user, 2026-11-24, revising the plan's recordings-only default): a live page on the site, the simulator as WebAssembly with the player (rule 12 amended: the site's second live page), and Three.js recordings from headless Chrome | an agent's playground is something to drive, not only to watch |
| C9 | First circuit a 555 LED blinker, freeform (one DIP-8 dead-bug at the center, 7 parts around it, battery leads); second a two-transistor multivibrator with heatsinks | a DIP at the center is the user's picture; the second needs the heat management |
| C10 | The simulator's core has no threads, files or clocks: the same crate runs native (the extension, MCP) and as WebAssembly (the live page) | the live page is a build, not a port |
| C12 | Parts carry their markings, and the cell reads them (the user, 2026-11-24: "a way to look at a component and recognize its label/value (e.g., resistor color bands, or some ID on a capacitor)"): resistor bands, capacitor codes, IC part numbers, drawn on the models; `identify PART` through the microscope, oracle or sensed (the picture decoded, with a confidence, able to fail) | the agent should check what it picked as a person at a bench does |
| C13 | A universal component tester with probes on arms (the user, 2026-11-24: "a tool that can measure a component electrically after picking before placing ... think universal tester with robotic arm probes of a suspended component instead of using a ZIF socket"): one arm holds the part in free air, two touch probes to its leads; R, C and ESR, L, diode drop and polarity, transistor type, pins and hFE; parts' electrical models and faults as data; `verify PART` against the netlist and the marking | a wrong or failed part is caught before it is soldered in |
| C15 | Leads and wires are formed and trimmed (the user, 2026-11-24: "we will need an arm/manipulator to bend wires, and one to cut excess leads off components or to cut a wire from a spool"): an eighth tool on every rack, a bender with mandrels; `bend`, `form` and `trim` (the flush cutter, also cutting wire from a spool); any arm takes either tool from its rack | a lead must reach its neighbor and stop at its joint; the four arms share every job by changing tools |
| C16 | Sacrificial supports, as a 3D printer's slicer adds them (the user, 2026-11-24: "weld a rigid frame to hold things on a 3D frame we can rotate and translate, and then late in the list of actions cut away this support structure"): a frame of steel wire (it welds well) welded from the spool, parts welded or soldered to it by tabs, the frame held by an arm or the vise and turned and moved as one rigid subassembly; late in the program the cutter trims the tabs and the frame falls away or is set aside; supports are not in the netlist, so the check fails while any remains; a conductive frame joins everything, so welds after it see every semiconductor in the path (clip, solder those, or weld before the frame) | the arms cannot hold every part of a growing circuit at every angle; a frame does, and goes when the circuit holds itself |
| C17 | Tool stations and a work positioner (the user, 2026-11-24: "certain actuators make sense to arrive from the side or bottom"; then "we do not need to assume robot arms with motorized joints ... actuators that come in straight from the side like a telescoping pole with fewer degrees of freedom to say insert a soldering iron at a certain coordinate. The work gets rotated/translated to present the joint to be soldered to the solder tip"): a station is a tool on a linear actuator (a telescoping pole: one axis, perhaps a second to turn it) fixed in the cell along a chosen line -- from the side, from below -- that extends the tool to a fixed working point; a positioner (the stage grown to rotate, tilt and translate, or an arm holding the work) turns and moves the held work so a joint sits at a station's point, approached along its line; arms remain for picking, placing and holding parts to each other; stations, the positioner's axes and the arms that remain are data, the layout chosen by trying the pick, solder and weld programs | in step 12 the iron, feeder, clip, welder and tweezers all came down from above around one small lap and kept meeting; fixed tools on simple axes stay out of each other's way, cost less than arms, and reach a joint from below or the side, as soldering and welding machines do |
| C18 | A bench, not four arms (the user, 2026-11-24: "you are making this harder than it needs to be. There could be a turntable to hold the work. A long slender arm could reposition the work on the turntable (turn it on its side or upside down). The soldering iron could itself have a solder feeder on the same actuator. There could be pincers or probes that come in from the turntable side to hold things in place or provide heat sinks. We do not need many large robot arms fighting for access in a confined space"); replaces the four arms and their racks (the user's choice, 2026-11-24) | four large arms in one small work zone kept meeting each other and the work (steps 12 to 14); a turntable, one slender arm and small fixed actuators reach every joint without crowding |
| C19 | A bending rig forms leads (the user, 2026-11-25: "a rig with pins in slots could be used. an arm places a component's lead into this rig between the pins, and some pins move in opposite directions to force a bend. This only works on one plane. The same component flipped over could have its 2nd lead bent along the same plane, or if rotated along its axis the other lead could have an orthogonal bend. Such a bent leads component can then be trimmed, and moved to the soldering area to connect to a prior component") | a lead formed against fixed pins is how forming is done; a pincer swinging a lead in free air (step 16) is kept for small adjustments |
| C20 | Leads that cross are insulated with heat-shrink sleeving (the user, 2026-11-25: "we will need insulators, maybe shrinkwrap, to put on some component leads before soldering to prevent short-circuits when crossing circuits in 3D with small tolerances between the wires") | a sleeve goes on over a free end, before that end is soldered and before the lead is bent, then is shrunk with hot air; the shorts check ignores insulated spans; the planner sleeves leads where nets cross within a clearance; enameled wire (step 18) is the other insulated conductor |
| C21 | Surface-mount parts are built dead-bug, and enameled wire is the first insulator for connections (the user, 2026-11-26: "dead bug SMD components. Also, another way to avoid short circuits, simpler than adding heat-shrink (which we want to keep for components) is to use enameled wire where the insulation melts while soldering. So let's say there is a 5x5 ball grid array IC, we can precisely solder a very fine (30ga or higher) enameled wire to each of the ball contacts. This might require an actuator or mechanism to add solder paste to the grid or to the wire(s)") | enameled wire is insulated except where soldering burns its enamel off; sleeving stays for component leads; SMD parts are held pads up and wired; a BGA gets a paste dispenser and a fine wire to each ball |
| C22 | A lead or wire joined to another lead lies alongside it: a lap joint, its end bent so at least 3.2 mm (1/8 inch) of the two run parallel and touch (the user, 2026-11-26: "It would be better if components or wires attached to a dip leg (or any other component lead, actually) was parallel to it for the solder joint. This means at least a 1/8th inch bent end ... Too little overlap (or the current right-angle) is not strong enough. Too much overlap and the heat amount and duration can damage some components") | a right-angle butt joint holds by the solder alone; a lap of 3.2 mm or more is mechanically sound; more overlap is more metal to heat for longer, nearer the part's limit; a DIP leg has about 3.4 mm of straight run below its body |
| C23 | A wire may instead be wrapped round a lead's end, 1.5 to under 2 turns, by a wrap tool that holds it taut while it is soldered and then cuts the excess (the user, 2026-11-26: "wire wrap the end, say with enameled wire, so that it is at least 1.5 turns ... a different actuator/tip that can wrap around a component less than twice (to avoid complications). The mechanism goes around and holds the wire tight while soldering and then cuts the excess wire") | a wrap is mechanically sound before the solder flows and fits where a lap does not (a crowded pin, a jumper's end); under two turns keeps the tool simple; enameled wire (C21) needs no stripping. The tool is arm A's (rack slot 8), not a station: it works on the joint already presented at the iron station, so it can hold the wire while the iron solders (a station could not be at the iron's point too) |
| C24 | The second circuit is built Manhattan style on a ground-plane tile: copper-clad board in the vise as the core, its top the ground plane, ten turret posts (two on the plane, one conductor: a part kind's `common` pins; eight on pads glued to it, each its own node, a net each); every part's lead lapped onto its net's post; a second tray (pockets 9 to 16) for a circuit of more than eight parts | the step asks for a ground-plane tile as a subassembly; pads a net each make every net reachable at the core, so the planner's rule (a lead alongside a core pin) builds a circuit with no single chip at its middle; posts stand up like a DIP's legs up, so lap joints work the same; the pincer gripping a TO-92's lead between body and joint is its heatsink clip |
| C25 | Several cameras, as data: fixed ones round the cell, the microscope, and a stereo pair; an agent switches between them over MCP (`cell_cameras`, `cell_look`) and sees what the chosen one shows; `measure A B stereo=NAME` triangulates both points from their pixel positions in the two lenses and reports the gap per axis with an error bound; sensed alignment may require each axis inside the tolerance with its error | the user, 2026-11-28: "more than one camera at different angles that the MCP can switch to ... stereo cameras to judge distance and ensure two leads are near each other in each dimension"; one view hides depth (a lead 0.5 mm in front of a post looks touching from the front), two lenses with a baseline measure it, and the error falls out of the geometry (baseline, distance, pixel size) instead of being made up; the microscope's stereo (C3) was planned since step 20 |
| C26 | The circuit as built is simulated electrically: the joints, wires and shorts the cell made (its connectivity, not the netlist), each part a model as data (resistors and capacitors from their markings, an LED by its color, a 2N3904 by a simple Ebers-Moll, the NE555 by a behavioral timer, the battery with internal resistance), solved over time by a small transient solver (modified nodal analysis, backward Euler, Newton for the nonlinear parts) in the simulator crate, native and in the browser; instruments are commands and MCP tools (an ohmmeter, a voltmeter, power on, a two-channel scope, a signal generator), usable on a circuit in progress or done | the user, 2026-11-29: test the circuit in progress and at completion, power it, see the LEDs flash or alternate and a scope's trace; simulating the build, not the netlist, shows what was really made (a missed joint, a short, a part in backwards behaves so); a solver of our own keeps the crate free of threads, files and outside processes (it runs in the page), and a few behavioral models are enough to make the two circuits behave as they do on a bench |
| C27 | A 2D mode: all of a circuit's wiring in one plane, a virtual PCB -- a flat non-conducting carrier on a 0.1 inch grid, rigid bus wire (solid tinned copper, about AWG 22) bent in the plane into straight runs and corners as traces; through-hole parts standing above the plane as usual, their leads bent down into it and lapped onto their traces; surface-mount parts set on the plane, their pads soldered to trace ends; a trace must lie in the plane within a tolerance, and on one layer no two nets' traces may cross or touch (a crossing routed round, or a jumper as a part); a planar router places the parts on the grid and routes the nets. Traces may also be enameled wire of several gauges (as data), and the bending rig forms a trace's whole 2D shape -- several bends, a semi-complex outline -- to be laid in one piece, held in place by a non-conducting putty, beside the others in the plane without crossing; where two nets must cross, a jumper over the plane (or, with layers, C28, a via to another plane) | the user, 2026-11-30: "all wires connecting components are in one plane (as if there was a virtual PCB). The rigid wires replace PCB traces. Components mount on this 2D plane as usual (3D) just the circuits are 2D", for through-hole and surface mount; a build that reads as a board, flat and testable, its traces checkable as a board's are |
| C28 | Layers of the 2D mode: wire planes stacked, each laid on the one below, a layer of non-conducting putty between them (a putty station: the putty, its thickness, how it is pressed flat, as data), vias as vertical wire posts through the putty; the router assigns each net to a layer (2, then 4); a layer insulated from the next but at its vias. Between bare-copper layers the insulation may instead be non-conducting tape, as in aircraft wiring (as data: its thickness, its width, how it is laid); a via is a via-like jumper from a trace on one plane to a trace on another | the user, 2026-11-30: "multi-layer 2D, where the different layers of a 2-layer or (say) 4-layer PCB are built using multiple 2D grids of wires in parallel planes separated by non conducting media, possibly a blue non-conducting putty (Loctite sells for holding things in place)"; a later variation, after the one-plane mode and SMD |
| C29 | A case as the frame: a plastic case with bolts or lugs fixed in it as anchors; the 2D grids (C27, C28) soldered to the lugs, so the planes and their parts are held as one rigid 3D structure inside the case, not by the vise | the user, 2026-11-30: "we might start with a plastic case with bolts or lugs to act as anchors and place grids on these lugs (soldered) to form a rigid 3D structure"; a build that leaves the cell finished, mounted in its enclosure |
| C14 | A tool rack beside each arm, each with all seven tools, in place of one shared rack (step 6, 2026-11-24) | four arms 900 mm apart with a reach of about 650 mm cannot all reach one rack; each arm's own changer keeps tool changes short |
| C11 | Videos are Three.js recordings, not Cycles renders; a scene can still be written as a render bundle -- a directory and zip needing only Blender -- for a render node, and the farm can divide one (the user, 2026-11-24: four always-on servers) | cheap videos by default, the farm's capacity on hand when a ray-traced film is wanted |

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | cell-decisions | (done 2026-11-24; meta) the user's answers recorded: C1-C9 accepted, C8 revised, C10 and C11; cell-live and cell-render-bundle inserted |
| 2 | cell-ext | (done 2026-11-24) `just new-ext cell ce "..."`; the simulator's skeleton: world, the parts library (`parts/*.toml`: DIP-8/14/16, TO-92, axial resistor and diode, radial electrolytic, ceramic disc, 5 mm LED, battery leads; pins as frames, grasp frames, thermal data with sources), the command table, text and JSON parsing, state as JSON; `ce:about`, `ce:p_arts`; Rust tests; the crate built for wasm32 (C10); C1 to C11 were accepted in step 1. Also exported: `ce:p_art` (a kind as JSON), `ce:c_ommands`, `ce:p_arse` (a program to JSON) |
| 3 | cell-arms | (done 2026-11-24) a six-axis arm from DH parameters: forward kinematics, closed-form inverse kinematics (nearest solution), limits, trapezoidal profiles, straight Cartesian moves; `joints`, `move`, `stage`, `vise`; the timeline; tests (FK of IK round trips, every limit refused). Also: `lift`, a rig home pose away from the wrist singularity, `ce:r_un`, `ce:s_tate`, `ce:r_ig` |
| 4 | cell-models | (done 2026-11-24) `CellModels.xtl` (`cm:`) through Bpy.xtl: the arm (pivots per the asset contract), the seven tools, rack, trays, stage and vise, the microscope on its gantry, every part kind (resistor bands from the value); `.glb` and `.rig.json` each; a check reading the `.glb` back against the rig; turntable stills |
| 5 | cell-player | (done 2026-11-24) `three/web/static/cell.js`: `cell`, `rig`, `part`, `track`, `attach`, `step`; the scrubber, the steps list, speed, ghosts of the finished circuit; `window.cell` (play, seek, state, stop); checked headlessly; `ce:s_cene` writes a timeline as calls |
| 6 | cell-grip | (done 2026-11-24) collision along every motion (`parry3d`), tool changes at the rack, `pick`, `place`, `align` as expanded motions, grasp, attach, release, falling; protective stop on collision; `dry=1`, `rewind`. Also: a rack beside each arm (C14), the gantry raised, `reset circuit=demo`, the player's tools and falls |
| 7 | cell-live | (done 2026-11-24) the live page: the simulator as WebAssembly, the player, X_eTaL in the page; every arm and tool driven from controls and a command box (the same command text), results, refusals, dry runs, rewind, the scrubber; `just ext cell publish` to `pages/cell/live`; a Three.js recording of a session |
| 8 | cell-live-fix | (inserted and done 2026-11-24, the user: the recording flashed and was often blank; "I wanted the interactive version where I could step through the list") the page recorded from one Chrome through the DevTools protocol, every frame drawn; Previous and Next step in the player (and the arrow keys), each item in turn; the page opens with pick loaded; the site shows it first; stepping checked headlessly |
| 9 | cell-site-links | (inserted and done 2026-11-24, the user: "no obvious link to .../cell/live/ -- it should be in the menu on the left"; the video "really poor quality") the site's menu: a Live group at its top and featured demos' entries going to their pages; the cell's video at 12 frames a second and full width |
| 10 | cell-heat | (done 2026-11-24; moved ahead of cell-mcp 2026-11-24, the user: "where is the gripper holding a soldered subassembly with two components soldered together?"; also a program where one arm holds the DIP, another aligns a resistor's lead to a pin, a third solders it, and the pair stays joined, held)  the thermal network, the iron (set point, limited heater), solder alloys (SAC305, Sn63Pb37), feeding, wetting, joint results, heatsink clips, part damage, remelting of neighbors; `heat` and `joint` calls and a color ramp in the player; tests against analytic RC decay |
| 11 | cell-mcp | (done 2026-11-24) `extensions/cell/mcp`, `xetal-cell-mcp`: the generic and typed tools from the command table, the page on 8470 with each result pushed to it, sessions saved as programs; a scripted MCP client in the tests; Claude Code given the server places the DIP and a resistor lead to lead |
| 12 | cell-weld | (done 2026-11-24) capacitor-discharge spot welds: energy window by material, the current's path, the transient risk to semiconductors refused unless allowed, grounding clips |
| 13 | cell-stations | (done 2026-11-24; inserted, C17) tool stations and a work positioner: a station's tool on a linear actuator (extend, perhaps turn) along a fixed line from the side or below, its working point; the positioner's axes (rotate, tilt, translate) carrying the vise and what it holds; `present JOINT at=STATION` moves the work so the joint is at the station's point, approached along its line, and the station's `touch`, `feed`, `weld`, `clip` work from there; the arms that remain pick, place and hold; models for stations and the positioner; layouts tried on the pick, solder and weld programs (collisions, reach, clearance), the chosen one kept and the others' results recorded; the player, live page and MCP tools follow; tests and recordings updated |
| 14 | cell-clash-fix | (done 2026-11-24; inserted, the user: in solder-stations the tweezers were lowered into a solid object, and the resistor touched two of the DIP's pins) the checker let a carried part through the stage, vise and jaws (tweezers whose tip was on any part's grasp allowed the whole stage, and the carried part is always at their tip); fixed, and `place` allows nothing; `World::clashes` (overlaps, and shorts: leads touching that are not a joint's) after every command of every program, in a test; `align` records its joint; parts sit higher in the vise; the programs approach from clear sides (the resistor's lead square to the pin row, pin 3 alone); solder and solder-stations recorded again |
| 15 | cell-bench | (done 2026-11-25: pincers, the iron with its feeder, one arm; the slender arm's model and turning the work over moved to step 17; inserted 2026-11-24, C18) the bench replaces the four arms: a turntable holding the work, one long slender arm that picks and places and turns the work on its side or over, an iron station with its feeder on the same actuator, pincers and probes from the turntable's side to hold parts together and sink heat; the four arms, racks and tool changes removed; pick, solder and weld programs rewritten for the bench, clean by `clashes`; the live page, MCP tools and recordings follow; later steps (wire, leads, supports, scope, identify, tester, planner) re-planned for the bench |
| 16 | cell-leads | (moved ahead of wire 2026-11-25, the user: "we need some logic around bending leads and cutting excess leads"; inserted 2026-11-24, C15) at the bench: a bender (an eighth tool and slot on every rack): `bend` a lead or wire about a mandrel at a distance, with minimum radius and work hardening; `form` common shapes; `trim` excess leads with the flush cutter (the cut piece falls unless held); leads' shapes as state, drawn, used by collision and sag; tests |
| 17 | cell-bench-arm | (done 2026-11-25: the arm half as thick, collision solids to match; the work turned on its side, upside down out of reach in the vise; from step 15, C18) the slender arm: a thinner, longer model through Blender, its collision solids to match; the arm turning the work over on the turntable |
| 18 | cell-wire | (done 2026-11-25 at the bench: the feeder station S5, wire as a part of two pins, sag, enamel) the wire feeder and spools (AWG 22 to 34 as data), feed, hold, bend by motion with a minimum radius, cut, strip enamel by heat; wires as parts; sag of unsupported spans; `wire` calls drawn as tubes |
| 19 | cell-support | (done 2026-11-25: steel supports welded on by tabs, holding the work through a pincer, cut free and dropped; a frame of several waits for the planner; inserted 2026-11-24, C16) sacrificial supports: a frame of steel wire made with the wire feeder, bender and welder (or a ready-made frame part), parts welded or soldered to it by tabs, the frame held and turned and moved as one; `trim` cuts the tabs late in the program and the frame is set aside; supports marked as such, drawn in their own color, left out of the netlist (the check fails while any remains); the current's path through a frame in the weld risk; a demo building on a frame, turning it over, cutting it away; tests |
| 20 | cell-scope | the microscope: pan, tilt, zoom, focus, rotate, depth of field, stereo; its picture beside the cell; `snap` as a PNG from the page or headless Chrome; `inspect` and `probe`; oracle and sensed modes Done 2026-11-25 (published early): `scope` with aim, zoom, focus, rotate, following its aim through stage moves; `snap` records a picture; the player's picture beside the cell (a cutaway: tools more than 30 mm above the target left out); the solder fed, bends and fed wire drawn as they happen (the user: "does not show the solder being applied", "still no demo of bending or cutting wires"). The PNG, depth of field, stereo, `probe` and the sensed mode move to step 22 (identify), which needs pictures. Also (the user: "the spool of solder does not also advance ... do we also need a 3rd arm to apply flux"): the solder is flux-cored, each melt bringing flux active 4 s molten, wetting only while it is active, `dull` when molten longer without it; the feeder drawn riding on the iron. |
| 21 | cell-bend-rig | (inserted 2026-11-25, C19) a bending rig: pins in slots beside the turntable; the arm places a lead between them and they move in opposite directions to bend it in the rig's plane; flipped or turned about its axis for the other lead or an orthogonal bend; trimmed, then soldered to the work Done 2026-11-25: `insert`, `form`, `shear` and the rig as a fixture (bender.rs; backplate and post solid, pins drawn and animated); a U by turning the part end for end, a square bend with `roll=90`; the `bend-rig` program (an L, trimmed, then soldered); the live page opens on the rig. |
| 22 | cell-identify | (inserted 2026-11-24, C12) markings as data on every part instance (bands, capacitor codes, IC numbers, LED color) and drawn on the models; `identify PART`: the part turned or the scope moved to its marked side, then read -- oracle the value, sensed decoded from the scope's picture with a confidence; decoders (color code, EIA codes) with tests; an MCP tool In progress 2026-11-25: marks.rs decoders, marks on parts, `identify` oracle and modeled sensed; gravity fixed on the way (the user: "the integrated circuit got moved, rotated, and ended up floating in the air ... Parts need to be held in place"): a dropped part lands on what is below and rides the turntable or rests. Then the markings drawn on the models and the bands read from the page's rendered picture (Read the scope's picture: 4.7 kilohm at 0.87). Then printed text read from the picture against the page's own glyphs (C1 "104" = 100 nF at 0.72, U1 "NE555P" at 0.50). Done 2026-11-25. Not done: `identify` itself does not yet use the page's reading (the simulator has no picture; the page reads on demand). |
| 23 | cell-tester | (inserted 2026-11-24, C13) a probe tool; `test PART` with the part held in free air and two arms' probes on its leads: R, C and ESR, L, diode drop and polarity, LED, transistor type, pins and hFE, voltage drops; electrical models and faults as data; `verify PART` against the netlist and the marking; probes drawn; every kind and fault tested; an MCP tool Done 2026-11-25: on the bench the probes are the turntable's pincers (one arm); tester.rs models (value, tolerance, Vf, hFE; faults open, short, reversed marking; wrong value and mislabeled through `value`/`expect`), `test`, `verify`; circuits tester and tester-b; no inductor kind, so no inductance. |
| 24 | cell-insulate | (inserted 2026-11-25, C20) heat-shrink sleeving: a sleeve station feeds and cuts tubing by size (materials/sleeve.toml), slid over a lead from its free end before that end is soldered or bent, shrunk by hot air (the thermal model, warnings for neighbors); a sleeved span is insulated for the shorts check but still a solid; refusals; drawn; a program where crossing leads of two nets short without it and not with it Done 2026-11-26: S6 (the wire nozzle feeding sleeving), materials/sleeve.toml, `sleeve`, `shrink`, bare-metal shorts check, `inspect shorts`, drawn; the `insulate` program. Not done: the sleeve's wall as a collision solid; a hot-air reflow model beyond a warning. |
| 25 | cell-enamel | (inserted 2026-11-26, C21) enameled wire insulates: the shorts check sees an enameled wire as insulated except where its enamel is stripped (per heated span at a joint); AWG to 40; the planner uses it for crossing connections, sleeving stays for component leads Done 2026-11-26: stripped spans per node (WireInfo.bare), Part::insulated (sleeves and enamel), the shorts check and inspect shorts over them, AWG 36 to 40, the `enamel` program. |
| 26 | cell-planner | `CellPlan.xtl` (`cp:`): a netlist as text to a placement worked out as arrays (the core at the origin, each neighbor out along its pin, spans and clearances checked) to a command program, with supports (C16) where a part cannot be held when it is joined, cut away at the end; `just ext cell preview NAME` is the slicer Done 2026-11-26: CellPlan.xtl (netlist parsing, tips turned into the cell, fanned directions, clearance, side-at-a-time order, the program), `bring` in the simulator, `ce:t_ips`, `just ext cell plan NAME`, nets/plan.net and its program (four good joints, no shorts), the golden cell-plan. Not done: the MCP tool cell_plan (the server cannot run X_eTaL yet), sleeving or enamel where nets cross, supports, neighbors other than axial parts. |
| 27 | cell-lap-joint | (inserted 2026-11-26, C22) lap joints: an attaching lead or wire bent so 3.2 mm or more of it lies alongside the target lead; bring/lay bring it alongside; the joint records its overlap; the thermal model heats the overlap's mass; inspect judges it (under 3.2 mm weak, over the part's heat bound too much heat, a butt joint weak); the planner and the lead-to-lead programs moved to it Done 2026-11-26: Joint.lap (measured within touching plus 0.15 mm and 15 degrees of parallel, at making and freezing), the solder linked to every lead node along the lap (conductance with the lap), `weak` under 3.2 mm (it conducts; check lists it), `inspect` gives the lap and calls over 6.4 mm long; `bring lap=` (the bent end alongside, refused for a straight lead), `wire lap=` (jumper ends formed down the legs); the chip legs up (dead-bug: circuits may kit a part on its back, a grasp facing down is taken from above); the planner makes legs-up lap joints (check: 4 of 4, every joint a good 3.6 mm lap); programs/lap.cell on the live page with a side view; the player draws a lap's solder as a fillet along it. The older feature programs still make butt joints (weak): step 30. |
| 28 | cell-blinker | the 555 blinker built end to end from its netlist; `cell_check` passes (connections equal the netlist, nothing damaged); the live page's first circuit; a Three.js recording of the preview and stills from the scope; the extension's page In progress 2026-11-26: `check` (connectivity against a circuit's netlist), the blinker's circuit with its nets, `stage to=` (the planner's reset had been a relative turn), pincers that cannot pass each other on the ring, the planner pinching 3 mm from the body and ending with `check`. Then: enameled jumpers (`bring end=`, `from=`, `wire span=`), `park`, two leads at one pin one node. By hand rules (extensions/cell/tools/blinker-trial.py) 5 of the 7 nets are made: jumpers under the chip first (the second 1.2 mm up the legs, over the first), a lead of each part straight to a pin, the LED onto R3, long jumpers from free ends. Straight jumpers cannot finish it (3.4 mm under the chip for crossings): the user chose bent jumpers (2026-11-26), `wire ... via= via2=` and `lay`. Left: GND and the battery snap by bent jumpers, then the rules into CellPlan.xtl. Done 2026-11-27: built dead-bug, legs up, every joint a lap (programs/blinker.cell, written by tools/blinker-trial.py): check 7 of 7, no shorts; radial leads laid straight from above (bring lap= with a straight lead off its body's axis); circuit parts kitted with leads cut short (`leads =`) or turned (`roll =`); laps molten together on one leg are one fillet (shared flux, within 5 mm); the battery snap set on the turntable and jumped to pins 8 and 1; on the live page as the first circuit; recorded; the page says what is simulated and what is illustrative. The planner learns these rules in step 31. |
| 29 | cell-wrap-joint | (inserted 2026-11-26, C23) wrap joints: a wrap tool winds an enameled wire 1.5 to under 2 turns round a lead's end, holds it taut while the iron solders, cuts the excess; the wire holds the helix; under 1.5 turns weak, 2 or more refused; the planner uses a wrap where a lap does not fit Done 2026-11-27: the wrap tool (CellModels.xtl, rack slot 8), `wire ... wrap=T` (each end fed past its lead just below the tip, long enough for the turns and a tail), `wrap ARM on= around= turns=` (the bit over the lead's end, the wire's end a helix round it, held while the iron solders), `snip ARM on=` (the tail cut, the bit lifted off); Joint.turns, weak under 1.5, 2 or more refused; the solder linked along the turns; programs/wrap.cell on the live page (a side view), recorded; the player draws a wrap's solder clear over its turns. The planner choosing a wrap where a lap does not fit: step 31. |
| 30 | cell-lap-programs | (inserted 2026-11-26, C22, found in step 27) the feature programs that still make butt joints (solder, solder-stations, bend-rig, leads, wire, enamel, insulate, turn, support, ...) moved to lap joints, their tests back to good, goldens and recordings redone Done 2026-11-27: solder-stations, bend-rig, leads, wire, enamel and insulate make lap joints with the chip legs up (circuit lap); solder.cell stays the butt joint that shows why it is weak; the insulate joggle is gone (the bent end longer than the lap clears the pins by 0.7 mm); the legs-down crossings the physics tests need kept as test fixtures (rust/tests/fixtures); solder-stations re-recorded. |
| 31 | cell-plan-blinker | (inserted 2026-11-27, found in step 28) CellPlan.xtl learns the blinker's rules from tools/blinker-trial.py: jumpers between legs first, leads laid alongside from outside (axial bent, radial lowered), lead-to-lead laps, lapped jumpers with from= and via=, laying order, a kitted part on the turntable; the planned program checks 7 of 7; it chooses a wrap (C23) where a lap does not fit (a crowded pin, a jumper's end) Done 2026-11-27: the planner searches, the simulator disposes: a session cell in the extension (ce:b_egin, ce:a_ttempt kept only if every command is ok; ce:f_rame, ce:k_ind, ce:n_extWire, ce:j_oined), cp:b_uild over a netlist of nets (nets/blinker.net): core jumpers, parts in order (axial, farthest reaching, kitted), core targets before lead targets, finishing each part's leads at once (jumpers, posts), candidates kept in the order that suits later steps (low routes first); programs/blinker.cell is planned (check 7 of 7), refusals kept as comments; golden cell-plan-blinker. The wrap choice where a lap does not fit is not needed by the blinker and not yet a rule. |
| 32 | cell-render-bundle | `just ext cell bundle NAME`: a directory and zip a render node runs with only Blender -- scene.py, the `.glb` assets, job.toml with hashes, render.sh (a frame range, resumable), encode.sh, README.txt; a farm job kind `bundle`; tried with a few stills, no film unless asked Done 2026-11-27: models/cell_player.py (the cell's scene calls posed in Blender each frame as cell.js does; checked against the simulator's expects to 0.001 mm); scripts/cell-bundle.sh and just ext cell bundle NAME (scene.py, calls.js, models, render.py, render.sh, encode.sh, job.toml with sha256s, README.txt; directory and zip); a farm job kind bundle (a film of the bundle's scene, its frames from job.toml; self-test); jobs cell-blinker and cell-blinker-stills; hosts: large12, beast48, queenbee always on, big72 at beast48's speed once back (the user, 2026-11-27); stills of the lap and blinker bundles rendered on super from the unzipped bundles alone. |
| 33 | cell-mcp-agent | (inserted 2026-11-27, the user: the cell controllable by an AI agent again) MCP tools cell_netlist, cell_attempt (kept only if all ok), cell_plan (CellPlan.xtl's plan returned); a real Claude Code session over MCP. Done 2026-11-27: the three tools with a client test; cell_state gives each part's pins (tip, direction, last straight run); the release message truthful for a soldered part; Claude Code (the cell's tools only) made R1.1 to pin 8 and R2.2 to pin 6 as good 3.7 mm laps in 25 turns (programs/claude-lap.cell); just ext cell agent NAME reruns a goal (mcp/goals). |
| 34 | cell-multivibrator | two TO-92s that need heatsinks, a small ground-plane PCB tile as a subassembly, wire jumpers; the agent's own build over MCP recorded beside the planner's In progress 2026-11-28: the tile (C24) and the circuit; `bring lap=` comes in level from its lead's side; the whole circuit by hand (tools/multivibrator-trial.py): 8 of 8 nets, every joint a lap, the right side and battery with the stage turned half round; on the live page; both players carry a part that settles onto the turntable. Learned for the planner: on each side the LED before its capacitor; bend with the stage home (`toward=` is the cell's); cut a bent lead short before jumping it; return from a station, then turn; a crowded side built with the stage turned, not mirrored. A pincer on a TO-92's lead is its heatsink (test: the body warms 2.1 C clipped against 47.5 C bare). The planner and the agent's build over MCP moved to step 35 (each planner run is 30 to 70 minutes, and the hand build needed new moves) |
| 35 | cell-plan-multivibrator | (inserted 2026-11-28, found in step 34, as 31 was for the blinker) CellPlan.xtl learns the multivibrator's rules from tools/multivibrator-trial.py (the tile as core, laps before jumpers, a pincer as a TO-92's heatsink, the LED before its capacitor, a bend with the stage home, a bent lead cut short, a crowded side built with the stage turned half round, the battery's end turned from the arm) and plans nets/multivibrator.net to 8 of 8; then the agent's own build over MCP, recorded beside the planner's and the hand build In progress 2026-11-28: the planner built for release and its candidates tried side by side (`ce:t_ryFirst`, a batch per core, the first in order kept: the same program; 41 minutes to 2); an attempt refused when a joint comes out not good or a short is made; new rules (axial laps before their jumpers, a part on its least shared net, an LED before a part reaching as far with its cathode bent toward its post and cut, a TO-92's free leads bent out of the row, crossing jumpers near the target's end, a part or jumper retried with the stage turned half round, the battery with the end it joins facing it, each ground post in turn); `programs/multivibrator-planned.cell` checks 8 of 8 (golden cell-plan-multivibrator, on the live page); the blinker replanned, 7 of 7, in 44 s. Then the agent's build over MCP (goals/multivibrator.goal, capped at 2 hours): 6 of 8 nets, nothing damaged, every joint good, 182 turns, 95 minutes, 14 USD; both bases left unjoined, their posts hemmed in by then. 69% of its time was in the cell's tools, 96% of that its rewinds, each replaying the rewinds before it (twice as long each time, the eighth 40 minutes): fixed, its session replays in 229 s, not 4335 (test: twelve rewinds in a row in 8 s). Dev builds optimize every dependency: the gate 51 minutes to 13 |
| 36 | cell-agent-tools | (inserted 2026-11-28, found in step 35: the agent's build named what got in its way) cell_attempt_first (candidates side by side in one call, as the planner's ce:t_ryFirst); a per-part and per-joint state query; a route check with the contact point; waypoints for lay; a lap along a lead; rework (desolder, flux); rewinds from snapshots; each tested in-process on the server's Session, timed where speed is the point; the agent's build run again and compared Done 2026-11-29: src/search.rs (try_on, first_taken) shared by the planner and the server; cell_attempt_first, cell_part, a strict cell_attempt (a joint not good, solder that did not melt, a new short); rewinds from checkpoints (every 50 commands, Arc-shared); a collision's contact point; lay mm= and via=; a lap at a point along a lead; flux and desolder; the playback to 32x and the step list following the current step (the user). The agent again: 8 of 8, 123 turns, 19 minutes, 7 USD (6 of 8, 182, 95, 14 before). Its next asks (a pincer drawing heat, the core's frame, a lap's side, a route preview, a pincer moved aside, refusals that suggest, flux at risk) for a later step |
| 37 | cell-power-up | (inserted 2026-11-29, C26, the user) the circuit as built simulated electrically: a transient solver (modified nodal analysis, backward Euler, Newton), models as data (R and C from their markings, LED by color, 2N3904, NE555 behavioral, the 9 V battery); instruments as commands and MCP tools (probe, voltage, power on, scope, gen); the live page's LEDs glowing by their current over the run and a scope panel; tests against the hand formulas and Ohm's law, a miswired build behaving miswired Done 2026-11-29: src/electric.rs (MNA, backward Euler, damped Newton, a step halved to picoseconds at an edge; Ebers-Moll with junction capacitances -- without them the multivibrator's loop flips in no time and Newton cycles at the fold); src/power.rs (the circuit from check's conductors and the tester's models, a 555 behavioral while powered, the battery 9 V behind an ohm); commands power on, volts, osc, gen, probe (an ohmmeter: unpowered, ICs open) -- MCP tools from the command table; tests: Ohm's law, an RC, an LED, the 555 and multivibrator formulas (the multivibrator's own: an LED in the collector shortens the swing, faster than the textbook's 0.69 R C), a transistor gone open, a generator's sine; the live page's Power on (LEDs glowing by their current, a two-channel scope screen; &power in the address). Also: this repo moved to X_eTaL bcdd353 (the user), the HEX1000 models reviewed |
| 38 | cell-cameras | (inserted 2026-11-28, C25, the user) cameras as data (fixed round the cell, the microscope, a stereo pair), each a pinhole with a pose, field and resolution; MCP `cell_cameras` and `cell_look` (what is in view: parts and pins with pixel positions, hidden or not; later the page's picture); `measure A B stereo=NAME`: both points projected into each lens, pixels rounded with noise, triangulated, the gap in x, y and z with its error bound (from baseline, distance, pixel size); a hidden point refused; sensed align uses it; tests of the triangulation and its error; the page's camera chooser and the stereo pair side by side Done 2026-11-30: cameras.toml (front and side across the work, top, the vise, a stereo pair 40 mm apart; the microscope as one), src/cameras.rs (projection, rays, what hides a point -- collide::sight through the cell's solids -- triangulation with its geometric bound), measure A B stereo= [mode=oracle], MCP cell_cameras and cell_look, the page's view menu (a camera, or the pair side by side; lens= in the address); tests of projection, triangulation within its bound, the bound's z^2 and 1/B, a measured gap against the truth, hiding. Not done: a sensed align that waits for the gap's bound (the step said it can; nothing needs it yet) |
| 39 | cell-2d-plane | (inserted 2026-11-30, C27, the user) the 2D mode for through-hole parts: a flat carrier on a 0.1 inch grid, rigid bus wire bent flat into traces, parts above the plane with their leads bent down into it and lapped onto their traces; checks: traces in the plane, no crossings or touches between nets; a planar router (placement on the grid, routing, a jumper where it cannot); a circuit built in 2D, checked and powered; the live page Done 2026-11-30: parts/plane-board.toml (a bare FR-4 board, 60 by 40 mm, no pins: `bare = true`) and its model; circuits/blinker-2d.toml; `wire ... path=` (corners, any number); src/route.rs, the planar router (each net's tree a chain more than a star, each link a grid path that turns as little as it can and never within 2 mm of its ends, through no other net's pin spot or trace, a keepout under each chip; the open links said); src/plane.rs, the builder (each part formed and its legs trimmed at the cutter to about 4 mm, in passes so no piece falls on the board; let go onto the board, the chip last; each link a bare AWG 22 trace laid flat 0.65 mm over the board and lapped up two legs at that height, its `foot`, not at the tips, which rest on the board; a jumper over the board where the plane cannot; the battery snap beside the vise, jumped in high over the edge), `plane::faults` (traces flat, no two nets' traces within a wire's width); programs/blinker-2d.cell (`just ext cell plane`): 7 traces, 8 jumpers, 7 of 7 nets, no faults, the LED flashing at 1.3 Hz; the live page's program menu. Fixed on the way: a lap end on a formed lead followed the lead as it came, not as formed. Not done: placement (the parts' places are given; four links cross on this one and go over as jumpers) -- a placer belongs with the layers (row 43) |
| 40 | cell-smd-deadbug | (inserted 2026-11-26, C21) surface-mount parts dead-bug: pad kinds (0805, 1206, SOT-23, SOIC-8) held pads up by a vacuum nozzle or a pad holder, fine enameled wire and jumpers soldered to pads, the tester on pads, SMD codes read, laid out by the planner; a small SMD circuit built |
| 41 | cell-2d-smd | (inserted 2026-11-30, C27) the 2D mode for surface-mount parts: each set on the plane, its pads soldered to trace ends (wire ends aligned to pads, placed by a pad holder or vacuum nozzle), mixed with through-hole parts; a small SMD circuit built in 2D, checked and powered |
| 42 | cell-bga-wire | (inserted 2026-11-26, C21) a 5x5 BGA held balls up, a solder paste dispenser station (S7), an enameled wire of AWG 30 to 40 brought to each ball with the precision that needs, reflowed by hot air or the iron, routed out without shorts, every ball inspected and the 25 nets checked |
| 43 | cell-2d-layers | (inserted 2026-11-30, C28, the user) stacked wire planes with a non-conducting putty between them (a putty station as data), vias as vertical wire posts through it, the router assigning nets to layers (2, then 4); checks: traces in their planes, layers insulated but at vias, no crossings within a layer; a circuit built in 2 layers, checked and powered; tape (as in aircraft wiring) as the other insulation |
| 44 | cell-case-frame | (inserted 2026-11-30, C29, the user) a plastic case with bolts or lugs as anchors; the 2D grids soldered to the lugs, a rigid 3D structure in the case; a circuit built so, checked and powered |
| 45 | cell-release | docs, README catalog, recordings on the site, the live page and the site checked online, a retrospective, `just gate --full` |

Later (a saga of its own): SMD (0805, SOT-23, SOIC-8) joined by
30 to 34 AWG wire, spacing for air cooling, sensed mode as the
default, and what a physical cell's controller would need.

Asks of X_eTaL: none known. The simulator's state crosses ABI V1 as a
path to a JSON file (A15) until handles are needed.

The executable saga is queued at `.agentrail-queue/assembly-cell/`:

```sh
agentrail --saga .agentrail-queue/assembly-cell next
```

Use that `--saga` argument for begin, complete and the other state
commands; commit both saga records in this repository.

## Saga 18 -- evolving-game's open asks of the board player

Queued 2026-12-12 (the user: "queue the evolving-game player fixes"),
from `../../sw-fun/evolving-game/docs/xetal-extensions-asks.md` as of
its commit of 2026-11-23. Four rows there are open; one is already
done here:

| Ask | Here |
| --- | ---- |
| a scene with an unknown call is not drawn | landed 2026-11-17 (d27c0cf, Saga 15 step 40): skipped and counted (`count().unknown`). Their row is stale; their repository marks it, not this one |
| a piece's own name | step 1 |
| weather that falls (snow, rain; later a flash) | step 2 |
| music in the browser | step 3 |

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | board-piece-names | `piece(model, from, clip, t, to, dt, name)`: an optional last argument; a named piece is the piece of that name in the scene before, whatever the order; a new name appears where it is (no slide from another's place); a name gone is dropped; unnamed pieces keep today's matching by model and order, so scenes written before are drawn as before. Golden `three-board` gains named pieces; a headless check that one of three named pieces leaving moves no other |
| 2 | board-weather | `particles('snow' or 'rain', place, rate, wind, seed)`: falling over a 20 by 20 tile field kept round the picture (round the eye under `eye`, over the view under the board's camera), from well above the ground down to it, drifting with the wind; rate is flakes or drops a second over that field; deterministic from the clock as the other kinds (`?t=` stills the same every time); `flash(strength, seconds)` for lightning. evolving-game's winter stage line as the test |
| 3 | board-music | `web/static/music.js` beside `board.js`: the calls `music('set', 'PHRASE ...')`, `seconds(PHRASE, s)` and `volume(v)` as text naming no player; files `music/VERSION-PHRASE.ogg`; each phrase scheduled on the audio clock and trimmed to its seconds, a new plan starting at the end of the phrase playing, the volume a short ramp, started by the first key or click; `game.js` passes a picture's music lines to it. evolving-game's own `web/static/music.js` (about 90 lines, same author) may be the start, its source noted. The scheduling tested in Node with a fake audio clock; no sound played on the user's machine |
| 4 | board-asks-release | the three extension's page, recordings of the named pieces and the snow (headless), `just gate --full`, the site checked; the landed commits listed here for evolving-game to mark its rows (this repository does not edit that one) |

The queued saga: `.agentrail-queue/board-asks/` (`agentrail --saga
.agentrail-queue/board-asks next`).

## Saga 19 -- arrays: binary array files

Queued 2026-12-12 (the user: "queue ... the arrays extension but
consider recent ../X_eTaL support for Bytes and what that changes").
Three asks, one piece of work:

- X_eTaL-circuits X1, an extension reading array files (XTLARR01 and
  safetensors) into X_eTaL, and X2, the reading and writing as a
  shared crate here, with no ABI dependency, that X_eTaL-gpu can
  switch to (`../X_eTaL-circuits/docs/xetal-extensions-asks.md`; the
  same file in X_eTaL-circuits-icl and -completion).
- reasoning-from-scratch RE1, a safetensors reader: the header, the
  tensor directory, a named tensor or a row range of it, bf16, f16 and
  f32 to Float, within ABI V1's 64 Mi elements
  (`../../sw-ml-study/reasoning-from-scratch/docs/xetal-extensions-asks.md`).
  Qwen3-0.6B's embedding table (151936 by 1024, 155.6 M values) is
  larger than that limit, so a row range is required, not a nicety.

**What X_eTaL's Bytes change.** X_eTaL decided T12 on 2026-12-12: a
`Byte` element kind (0 to 255; Eq, Ord and Bits, not Num; `i_nt`,
a checked `b_yte`, `b_yteWrap`; no Char conversion, encodings are
libraries), with bitwise operations (B34, landed in its step 278,
after this repository's pin c8b09e7), the type itself (its step 279)
and ranged byte files (its step 280, `[]B_GET` and `[]B_PUT`
proposed: a path, an offset and a length) still to come. With them X_eTaL
can read any file's bytes and pick a header apart itself. That
settles the split:

| Decision | What | Why |
| -------- | ---- | --- |
| AR1 | The bulk stays native and path-based: the extension reads a tensor (or rows of it) from the file and returns Floats or Ints; no payload crosses the ABI as bytes | 155 M values read once natively against copying them as bytes into X_eTaL and back out to decode; decoding IEEE floats from bytes in X_eTaL is possible with B34 but at interpreter speed |
| AR2 | `crates/xetal-arrayfile` (X2) holds both formats with no ABI dependency; its XTLARR01 behavior matches X_eTaL-gpu's `components/xir/src/binary.rs` (semantics and refusals) | X_eTaL-gpu switches without a change in behavior |
| AR3 | Once T12 is at this repository's pin, ABI V1 carries Byte arrays: a Byte element kind for array views (a new tag, or tag 5, reserved for demo-extensions' bytes, given that meaning: decided at that step; done in Saga 21 step 55 as array dtype 6, the reasons there), checked by the loader, made by the SDK, and converted both ways by `xetal-ext-values` (an arm for `Value::Byte`, as for `Value::Range`) | a program that read bytes with `[]B_GET` can hand them to native code; extensions that take data (digest) can take bytes, not text |
| AR4 | Then `ar:d_ecode` decodes a Byte vector as little-endian f32, f64, f16, bf16 or i64 for formats X_eTaL reads itself; and the facade's tests read an XTLARR01 header in X_eTaL (`[]B_GET` and B34) and compare it with `ar:s_hape` (A9: a pure version tested, not exported) | the native reader and the language agree on the format; headers need no native code where a program wants its own reader |
| AR5 | Steps 1 and 2 do not wait for T12; step 3 does, and moves the pin first (rule 4: its own commit, the gate run) | the asking repositories get X1, X2 and RE1 now |

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | arrayfile-crate | `crates/xetal-arrayfile` (X2): an array of a shape and its data (f32, f64 or i64); XTLARR01 `encode`, `decode`, `read`, `write` (refusing an existing file), `shape` from the header alone, a first-axis slice read without the rest of the payload; safetensors: tensor names, a tensor whole or a first-axis row range, F32 and F64 as Float, F16 and BF16 widened, I64 as Int; every refusal of X1's spec named and tested (version, tag, rank, reserved bytes, overflow, payload length; header length, JSON, offsets, overlap, dtype, missing name); X_eTaL-gpu's `binary.rs` read for its semantics; byte-level cases from X_eTaL-circuits' `adapter/tests/test_xta.py`, their source noted. Builds and tests on macOS arm64 and Linux x86_64 |
| 2 | arrays-ext | `just new-ext arrays ar "..."` over the crate (X1 and RE1): `r_ead` (any rank, as Float), `a_t` (a slice along the first axis, from 1), `r_ows` (rows `from` and `count` of the first axis: RE1's range), `s_hape`, `i_nts`, `n_ames`, `h_eader` (a safetensors file's header JSON as text); a path names an XTLARR01 file or `file.safetensors#tensor`, relative under the working directory or `XETAL_ARRAYS_ROOT`, no `..`; errors name the file and tensor; results over 64 Mi elements refused with the row range to use. The facade with its `##` blocks; reg tests; a demo and golden reading X_eTaL-circuits' `fixtures/gpt2-induction` (1.4 MB, copied with a provenance note): `attn.xta` and `capture.safetensors#attn` equal, shape `2 12 17 17`. The extension's page; the landed commit noted here for the asking repositories |
| 3 | arrays-bytes | blocked until X_eTaL's steps 279 and 280 land: move `XETAL_COMMIT` first (its own commit, the full gate); then AR3 and AR4: ABI V1 Byte arrays (`docs/abi-v1.md`, the loader's validation, the SDK, refusals tested), `xetal-ext-values` both ways, Bytes over `xetal-x`'s text channel (in the form X_eTaL prints them), `ar:d_ecode`, digest's SHA-256 and CRC-32 over Bytes, the XTLARR01 header read in X_eTaL against `ar:s_hape`; E14 updated |
| 4 | arrays-release | README catalog, pages, recordings if a demo shows something, `just gate --full`, a retrospective here; what landed, listed for X_eTaL-circuits, X_eTaL-gpu and reasoning-from-scratch |

RE3 and RE4 are Saga 20 (the user, 2026-12-13). RE2 (a BPE
tokenizer from `tokenizer.json`) waits for the user's decision: the
catalog held a tokenizer back as closer to the ML repositories
(docs/parity.md), and the asking repository expects a decline.

The queued saga: `.agentrail-queue/arrays/` (`agentrail --saga
.agentrail-queue/arrays next`).

## Saga 20 -- tensors: kernels and resident arrays

Queued 2026-12-13 (the user: "RE3/4 own saga"). reasoning-from-scratch's
RE3, generic dense kernels (a matrix product and a matrix-vector
product, f32 accumulation, portable, chosen at run time), and RE4,
resident arrays: weights and a KV cache loaded once into native memory
and named by handles, so a kernel takes a handle instead of copying
0.6 G values a token across the ABI
(`../../sw-ml-study/reasoning-from-scratch/docs/xetal-extensions-asks.md`).
RE3 is of little use without RE4: copying a 1024 by 3072 Float matrix
across the bridge costs more than multiplying it. X_eTaL's own
matrix product runs at 85 to 166 ns a multiply-add (its ask M16, its
Saga 22), so a 0.6 G multiply-add token takes about a minute there; the
asking repository's accelerated tier is this saga. A native forward
pass of a model is not asked for and not built: every operation stays
generic and is named by the program.

| Decision | What | Why |
| -------- | ---- | --- |
| TN1 | One extension, `tensors` (`tn:`), holds both the kernels and the resident arrays | a kernel over a handle must run in the process and library that own the memory |
| TN2 | Handles are Int ids the extension issues (docs/parity.md's plan, A15: no ABI change); `tn:f_ree` releases one; a freed or unknown id is a classified error naming it; `tn:l_ive` lists the live ones with shapes and bytes. ABI tag 7 (a handle the host drops for the program) waits for X_eTaL's native hook (E1), where a value's lifetime can be the language's | ids work over xetal-x today and in the browser later; an ABI change now would be redone when E1 lands |
| TN3 | Resident data is f32, row-major, whatever the file held (bf16 and f16 widened on load); results cross as Float (f64) arrays | f32 is RE3's accumulation; 0.6 G parameters are 2.4 GB, within every farm machine; bf16 storage only if memory is measured to matter |
| TN4 | Loading reads through `crates/xetal-arrayfile` (Saga 19 step 1) straight into native memory: a safetensors tensor or an XTLARR01 file of any size, never crossing the ABI; a cap on resident bytes (`XETAL_TENSORS_MAX_BYTES`, a default printed by `tn:l_ive`) refuses a load that would pass it | the 155.6 M-value embedding table loads whole; a runaway loop cannot take the machine's memory |
| TN5 | The kernels are `matrixmultiply`'s (a safe API, pure Rust, SIMD on arm64 and x86_64) for the product, and a chunked f32 loop for the matrix-vector product (bound by memory bandwidth); Apple's Accelerate (`cblas_sgemm`, the M1's matrix units) only as a measured option at step 3, since calling it is `unsafe` foreign code outside the ABI's validation (rule 2, A4), the user's decision then | the rule that authors write no `unsafe` stands unless a measurement is worth an exception |
| TN6 | Results are checked against X_eTaL's `'+ '* i_nner` within a stated f32 tolerance, on the reference tier's fixtures; speed is measured, not assumed, and recorded on the extension's page | the asking repository keeps its reference tier as the oracle |

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | tensors-kernels | needs Saga 19 step 1. `just new-ext tensors tn "..."` (RE3): `tn:m_atmul a b` and `tn:m_atvec a v` over Float arrays passed in, f32 accumulation (TN5); shapes checked, errors naming them; reg tests and Rust tests, parity with `'+ '* i_nner` (TN6) on random and edge shapes (1 by n, n by 1, empty); a bench recipe (`just ext tensors bench`) timing both against X_eTaL's product at 64, 256 and 1024 square and 1 by 1024 by 3072; the facade with its `##` blocks |
| 2 | tensors-resident | RE4 (TN2-TN4): `tn:l_oad path` (`file.safetensors#tensor` or XTLARR01, rooted as arrays' paths) and `tn:p_ut a` give a handle; `tn:g_et h` and `tn:r_ows h from count` (an embedding lookup) give Floats within 64 Mi; `tn:s_hape h`, `tn:f_ree h`, `tn:l_ive`; `tn:z_eros shape` and `tn:s_etRow h i v` for a KV cache; the kernels over handles (`tn:m_atvecH h v`, `tn:m_atmulH h b`, names settled at the step); every refusal tested (freed id, unknown id, the cap, a shape mismatch); a demo and golden on a synthetic fixture |
| 3 | tensors-bench | a synthetic set shaped as Qwen3-0.6B (generated into a temporary directory, never committed): load time, resident bytes, one token's 0.6 G multiply-adds as handle matrix-vector products, on max and on one Linux farm machine; the result recorded on the page and here; Accelerate measured beside matrixmultiply on max, and the rule 2 question put to the user with the numbers (TN5) |
| 4 | tensors-release | README catalog, the extension's page, `just gate --full`, a retrospective here; what landed, listed for reasoning-from-scratch (RE3, RE4) |

The queued saga: `.agentrail-queue/tensors/` (`agentrail --saga
.agentrail-queue/tensors next`).

## Saga 21 -- X_eTaL-VizForge's asks

Worked 2026-12-31 from `../X_eTaL-VizForge/docs/asks/X_eTaL-extensions.md`
(as of its X_eTaL-extensions pin 4eeba00), in a lane of its own
(`lane/vizforge-asks`), each ask a step added to the active saga and
closed there (`agentrail close`), in the order of least risk. This
table is the ledger of those asks: VizForge marks its own rows, not
this repository. VE5's step was added as 53 the same hour as the repin
`053-xetal-repin-b5587e34` in another place, and was renumbered 59
afterwards (`agentrail renumber --step`).

| Ask | What | Here |
| --- | ---- | ---- |
| VE5 | a documented way for a host in another repository to share X_eTaL's crates with the bridge | step 59 (added as 53), done (a83195fa) |
| VE4 | an error code an extension chooses | step 54, done (5514f349) |
| VE2 | bytes across ABI V1 | step 55, done (b958fa81) |
| VE1 | a general process extension | step 56, done (8ea9a564) |
| VE3 | the image extension: alpha, 16 bits a channel, a float format | step 57, done (b939cd0d) |
| VE6 | files of bytes through the bridge's store (filed while the lane ran) | step 58, done (313ac8d3) |
| VE7 | X_eTaL pinned at e1570044 or later, so that VizForge and this repository name one commit | step 60, done: `XETAL_COMMIT` is e1570044 |

| # | Step slug | Delivers |
| - | --------- | -------- |
| 59 | vizforge-ve5-host-crates | `docs/hosts.md` (the crates a host builds on, one copy of X_eTaL, linking an extension in); `scripts/link-xetal.sh DIR` (`just link-xetal`): `work/xetal` as a link to the host's own X_eTaL clone, refused unless that clone is at `XETAL_COMMIT`, a directory there never replaced, `--check`, a self-test in the gate; `scripts/xetal.sh` never checks out a commit in a linked clone. A `[patch]` table was the other form asked about: cargo patches registry and git sources, not path dependencies, so the link is the way |
| 54 | vizforge-ve4-error-codes | an error code a native function chooses, with no new ABI version: `OwnedError::coded("no-program")` (lowercase letters, digits, hyphens, at most 64 bytes); on the wire the first `chosen_len` bytes of the message, `chosen_len` being `AbiErrorV1`'s reserved field (0 from every extension built before, so those read as before; a host built before refuses a non-zero one rather than misread it); `CallError::Coded` and `chosen_code()` in the loader; the bridge's error text `CODE: MESSAGE`, `?error` and `?message`; `ffi:c_oded<` in `lib/Ffi.xtlm`, which raises `error[CODE]` from a facade (X_eTaL's store can only raise `error[io]`, so the facade traps and signals again); hello's `refuse` and its goldens |
| 55 | vizforge-ve2-bytes | Byte arrays across ABI V1 (Saga 19's AR3, done here ahead of its step 3, whose `ar:d_ecode`, digest over Bytes and E14 remain): array dtype 6, Byte, one byte an element, any rank; `ArrayData::Byte`, `Array::bytes`; the SDK's `bytes` and `byte_vector`, and `number` and `float_vector` read bytes as numbers; `xetal-ext-values` both ways (a Byte array is a Byte array, no longer Ints); the bridge's `?bytes`: `[]B_PUT "ext:E/F?bytes=SHAPE"` an argument and `[]B_GET "ext:E/F?bytes"` the call, bytes as they are; the macro's kind `bytes`; hello's `hx:b_ytes` and `kinds` counting bytes; goldens hello-bytes and hello-bad-bytes. The number AR3 left open: dtype 6 was taken, not value tag 5. Tag 5 as demo-extensions has it is a value of bytes with no shape, where AR3 and VE2 both ask for an element kind of array views (a picture's samples keep `h` by `w` by 4); dtype 3 is skipped in V1 as tag 5 is, and 6 follows the dtypes in use. Either number would be refused the same way by what was built before (an unknown dtype, an unknown tag), so the choice costs nothing to change before a release tags it. One source-level effect: a crate elsewhere that matches every `ArrayData` variant needs a Byte arm to compile against this |
| 56 | vizforge-ve1-process | `extensions/process` (`Process`, `pr:`; its plumbing `ProcessNative`, `pn:`): VizForge's `vizforge-proc` engine (MIT, same author, its source noted) with standard input as bytes, behind 30 native functions on Int ids (a function takes two arguments at most, so a spec is filled in several calls); the facade keeps the shape of VizForge's `Host.xtl` (`pr:c_ommand`, the setters, `pr:r_un` giving `(why, status, out, err, seconds)`, `pr:s_tart`, `pr:a_ny`, `pr:s_top`, `pr:w_ait`, `pr:o_utput`), adds `pr:i_nputBytes`, `pr:r_unBytes` and `pr:w_aitBytes` (VE2), and binds every function with `ffi:c_oded<` so each failure has its code (VE4: `no-program`, `no-directory`, `cut`, `failed`, ...); `pr:e_nv`, `pr:e_nv?`, `pr:e_nvOr`, `pr:f_ind`, `pr:t_emp`, `pr:c_lear`. Not taken from VizForge's host: the platform's name, memory and open files in use, and writing a file in one step (not processes; ask again if wanted here). Unix only. 10 Rust tests, 10 goldens, the `tools` demo; no recording (this lane records none) |
| 57 | vizforge-ve3-image | the image extension keeps alpha, 16 bits and floats, by addition (what existed reads and writes as before): `im:r_eadAlpha` (h by w by 4, not premultiplied), `im:w_rite!` takes h by w by 4 and, for a name ending `.exr`, writes OpenEXR 32-bit floats as they are; `im:w_rite16!` a PNG at 16 bits a channel; `im:d_epth` the bits a channel and the channels of a file; `im:r_ead` reads each level at the file's depth (k / 65535 from a 16-bit file, which was rounded to 8 bits before); `im:r_esize` keeps alpha. OpenEXR was chosen over float TIFF: it is what scene-linear pipelines exchange, and the `image` crate reads and writes it (feature `exr`). A JPEG with alpha is refused. Rust tests and goldens `image-alpha`, `image-jpeg-alpha`; pixels still cross the bridge as text (a Byte form of a picture, over VE2, is not asked and not built) |
| 58 | vizforge-ve6-byte-files | `ExtStore` passes `get_bytes` and `put_bytes` to the store it wraps for a path that is not `ext:` (they fell back on the defaults of a store that keeps text, so `[]B_PUT` wrote 21 bytes of marked text for 6 bytes and `[]B_GET` refused a file that is not UTF-8); a facade read as bytes is its text; `crates/xetal-ext-bridge/tests/files.rs` and the golden `hello-byte-file` (the ask's repro under `xetal-x`) |

No recording was made in this lane (rule 12: the site shows
recordings): the process extension's demo and the new functions have
none, and wait for a machine with the recording tools. `pages/` was
rebuilt at the lane's end (`just pages`), once the evaluator pins of
X_eTaL-hex1000 and of this repository were a reviewed pair again
(`HEX1000_REVIEWED`; `scripts/hex1000.sh` stops the build otherwise,
and did through most of the lane): the catalog gains process with no
recording, the documentation site the new facades, and with them what
the two repins before had left unbuilt. The literate pages were not
rebuilt (no Emacs there) and are as they were.

What the lane's container could not check, and what it found: the
blender goldens and cell's `cell-models` need Blender (20 and 1
failing there before the lane's first change, the same after its
last); the literate documents need Emacs (skipped). `scripts/check-web.sh`
says ok when a page crate's tests or formatting fail, since a failure
inside its subshell does not stop it: the page tests the lane broke
(counts of hello's functions) were found by reading its output and
fixed; the formatting differences it prints in `web/shell` and
`extensions/cell/web` were there before and are left.

## Saga 12 -- native hook (blocked)

Blocked on asks E1 (a native hook in X_eTaL) and E2 (`.xtlm`). Until
then only the designs below are kept current.

| # | Step slug | Delivers |
| - | --------- | -------- |
| 1 | native-survey | refresh the vendor; read what X_eTaL implemented (`[]S_VO` or a registration API); confirm A3-A6 against it |
| 2 | facades-native | each facade calls the native function directly; the bridge kept only as a fallback or retired; goldens unchanged (the proof that programs did not change) |
| 3 | bind-macro | `lib/Ffi.xtlm`: `ffi:b_ind<` generating a typed facade function from a signature; facades rewritten with it |
| 4 | release-2 | catalog, docs, retrospective |

Native hook design (for reference when E1 is discussed upstream;
research.txt): `[]S_VO` loads a library and resolves a symbol into an
ordinary callable whose X_eTaL type comes from the descriptor, e.g.

```
# Digest.xtl, once E1 lands
s := []S_VO "digest"                 # the package, found on XETAL_PATH
l:s_ha256 := { t -> "sha256" s_vo t } # or s gives typed functions by name
```

and today, through the bridge (A6):

```
# Digest.xtl, today
l:s_ha256 := { t -> t []N_PUT "ext:digest/sha256"; []N_GET "ext:digest/sha256" }
```

## Cross-cutting

- Move to a newer X_eTaL (`XETAL_COMMIT`) at a saga start or when an ask lands;
  never mid-step; its own commit; goldens and types re-run.
- When an ask lands, remove its workaround in the step that refreshes
  X_eTaL, and mark the ask landed.
- Since X_eTaL c8b09e7 (pinned 2026-12-11; its QD10, `[]ARGS`):
  `xetal-x`'s `command()` gives a bare script the words after it
  (`Command::script(file, cli.script_args)`), so `xetal-x prog.xtl -n 5`
  gives the program `-n 5`. Its `--ext` options are read only before
  everything else, so a program's words reach it untouched; a word that
  is not UTF-8 stops the run.
- A function that belongs in X_eTaL itself (a clock is a fair
  candidate for a quad) is proposed as an ask, not kept here silently.
- Static linking of several extensions into one binary: each
  extension's `xetal_extension_v1` is unmangled, so two linked into one
  binary would collide; saga 3 step 1 puts it behind a `static`
  feature, used only outside the root workspace (feature unification
  would otherwise strip the symbol from the shared libraries).
- The browser: saga 3. Each later extension whose crate builds for
  `wasm32` gets a live page in the step that builds it.
