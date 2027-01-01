# A host in another repository

`xetal-x` is one host of the extensions; an application can be another:
its own binary that runs X_eTaL's command line or evaluator in its own
process, with its own extension linked in. This page says which crates
such a host builds on and how it names X_eTaL, so that cargo builds one
copy of each X_eTaL crate.

## The crates

| Crate | For |
| ----- | --- |
| `xetal-ext-sdk` | writing the host's own extension (`export_extension!`, `function!`); no X_eTaL crate behind it |
| `xetal-ext-abi` | the values and the error an extension function works with; no X_eTaL crate behind it |
| `xetal-ext-loader` | the `Registry` a host calls extensions through; `default-features = false` leaves out loading shared libraries, for a host that links its extensions in (`Registry::load_static`) |
| `xetal-ext-bridge` | `ExtStore`, the store that sends `ext:` paths to the registry (docs/bridge.md); names X_eTaL's `xetal-store` |
| `xetal-ext-values` | the evaluator's values as ABI values with no text between (docs/abi-v1.md); names X_eTaL's `xetal-value` and `xetal-array` |

The host clones this repository at a commit it pins and names the
crates by path, as this repository names X_eTaL's.

## One copy of X_eTaL

`xetal-ext-bridge` and `xetal-ext-values` name X_eTaL's crates by the
path `work/xetal/` inside this repository. Cargo tells two path
dependencies apart by their paths: a host that names `xetal-store`
through its own clone and the bridge through this repository's gets two
`xetal-store` crates, and the store the host installs is not the one the
bridge's `Store` is. Path dependencies cannot be replaced with a
`[patch]` table (that works on registry and git sources), so the way is
a link:

```sh
# in the host's repository, after cloning this one into work/extensions
work/extensions/scripts/link-xetal.sh work/xetal
```

`scripts/link-xetal.sh DIR` makes `work/xetal` here a link to `DIR`, the
host's own clone of X_eTaL, after checking that `DIR` is at this
repository's `XETAL_COMMIT`. It refuses a clone at another commit, and a
`work/xetal` that is a directory of its own is left as it is (nothing is
replaced or deleted): use it in the host's clone of this repository, not
in a checkout that built its own X_eTaL. `scripts/link-xetal.sh --check`
says whether `work/xetal`, a link or a clone, is at `XETAL_COMMIT`.

Then the host's manifest names every X_eTaL crate through that one
path, and this repository's crates beside it:

```toml
[dependencies]
xetal-command = { path = "../work/extensions/work/xetal/components/cli/crates/xetal-command" }
xetal-store = { path = "../work/extensions/work/xetal/components/base/crates/xetal-store" }
xetal-ext-loader = { path = "../work/extensions/crates/xetal-ext-loader", default-features = false }
xetal-ext-bridge = { path = "../work/extensions/crates/xetal-ext-bridge" }
```

What the host keeps true:

- Its X_eTaL pin and this repository's `XETAL_COMMIT` name one commit.
  Move them together: a newer X_eTaL than `XETAL_COMMIT` may not build
  with these crates, which read the evaluator's own representation.
- Nothing under `work/extensions` is edited; the link is made inside
  the host's clone, under `work/`, which git ignores here.
- `scripts/xetal.sh` here never checks out a commit in a linked clone:
  it stops and says the pins disagree.

## Linking an extension in

An extension's crate has a `static` feature (`templates/extension`):
with it the crate exports no unmangled `xetal_extension_v1`, so several
link into one binary. The host registers each:

```rust
let mut registry = xetal_ext_loader::Registry::new();
registry.load_static(my_ext::__xetal_extension::descriptor)?;
let store = xetal_ext_bridge::ExtStore::new(xetal_store::Disk, registry);
xetal_store::install(std::sync::Arc::new(store));
```

before it runs X_eTaL's command line
(`crates/xetal-x/src/main.rs` is the worked example). An extension
whose windows or devices need the main thread is linked this way.

## Where programs find the facades

A program imports a facade by name (`"pr:" u_se< "Process"`), so its
directory must be on X_eTaL's library path. At this repository's
`XETAL_COMMIT` the command line reads that path from `XETAL_PATH`
alone, and a process may not change its own environment once threads
exist: `xetal-x` runs itself again with `XETAL_PATH` extended
(`crates/xetal-x/src/rerun.rs`), and a host does the same, or serves
the facades from its store (`ExtStore::with_facade`). From X_eTaL
e1570044 on, `xetal_command::set_library_path(dirs)` gives the
directories in the process, searched after `XETAL_PATH`'s and before
the standard libraries; a host uses it once its pin and this
repository's have moved there together.

## What a host gets from a failed call

`Registry::call` gives a `CallError`. When the native function chose
an error code (docs/abi-v1.md), it is `CallError::Coded { code,
invalid_argument, message }` and `chosen_code()` gives the code; a host
that raises X_eTaL errors itself (its own quads, its own `Store`) can
raise it under that code. Through the bridge's store the text is
`CODE: MESSAGE`, and a facade bound with `ffi:c_oded<` raises
`error[CODE]` (docs/bridge.md).
