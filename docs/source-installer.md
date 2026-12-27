# Source installer

`cargo gfx-ui-shadcn add button card dialog` installs native Rust component source into the
selected application. It does not add a `gfx_ui_shadcn` library dependency. Applications own
and may edit the installed files. The source bundle is built with the CLI, so installing
components needs no remote registry service and no React/browser runtime.

## Usage

Install the command from this private repository with normal Git credentials:

```shell
cargo install --git https://github.com/Jianqoq/gfx_ui_shadcn.git --locked cargo-gfx-ui-shadcn
cargo gfx-ui-shadcn add button card dialog
```

The first `add` initializes `src/ui` automatically. To choose another namespace/backend first:

```shell
cargo gfx-ui-shadcn init --module widgets --backend dx12
cargo gfx-ui-shadcn add button card dialog
cargo gfx-ui-shadcn list
```

`init` and `add` accept `--dry-run`, `--manifest-path` and `-p/--package`. At a virtual
workspace root, choose a package explicitly. A package containing a library and binary uses
the library entry; otherwise an unambiguous binary is selected. Rust edition 2024 is required.
`init` accepts `auto`, `dx12`, `vulkan` or `metal`. Automatic selection preserves an existing
renderer backend, including inherited workspace features, then defaults to the host platform.

The command creates `gfx-ui-shadcn.toml` and `gfx-ui-shadcn.lock.json` beside the selected
package manifest, adds the namespace declaration to its Rust entry, and copies transitive
native modules, required assets and license notices. Import from your own module, for example
`crate::ui::button::Button`. The same independently composable native API remains available.
The renderer and other actual production dependencies are added to `Cargo.toml`; Cargo creates
or updates its normal dependency lock when the project is built.

## Distribution notices

The binary links CLI dependencies that the component crate never uses. The notice
generator walks both Cargo graphs separately. Run `python tools/dependency_notices.py`
after updating the lockfile, then `python tools/dependency_notices.py --check` and
`python -m unittest tools.test_dependency_notices`.

Run `cargo gfx-ui-shadcn licenses` from any directory to print the executable notices
and the license files embedded with its component sources. Include this output with
binary distributions. The installer copies the source notices into the application.
The CLI-only dependency list stays with the executable.

## Ownership and mutation invariants

- The bundled native roots use ordinary external module declarations in `src/lib.rs`; unrelated
  unregistered source trees are excluded from the command.
- Asset bundling preserves binary data independently of file extension. Installation still
  selects referenced data from the component dependency closure and retains license notices.
  A failed-first regression covers the ICU search tables being omitted by a font/text-only filter.
- Dependencies come from the production Rust module graph. There is no separate manually
  maintained component dependency list. Test-only modules and fixtures are not installed.
- Rust syntax is parsed before rewriting crate paths, including grouped imports and `$crate`
  paths in macros. String contents and visibility restrictions retain their meaning. Asset
  includes follow the emitted source depth. The output is formatted Rust, not byte-identical
  upstream text.
- The full native APIs are copied, including helpers for components a binary has not used yet.
  The generated namespace allows dead-code diagnostics and individual reexports allow unused
  imports; ordinary import, type and borrow diagnostics stay enabled.
- The namespace reserves `gfx_ui` for `pub use gfx_ui;`. Importing a renderer type is not a
  substitute for that namespace export. Conflicting custom bindings fail before mutation.
- An existing renderer must use the source bundle's exact Git URL and revision. The installer
  does not silently replace an incompatible renderer or resolve Cargo source aliases. Unify
  those declarations before installing. Workspace dependencies remain inherited.
- Hashes describe installed source baselines, not an external dependency. Repeated `add` is
  idempotent. Changed or conflicting source fails before any writes; there is no automatic
  overwrite of local edits. Existing custom namespace declarations and comments are preserved.
  Reconcile edited component files explicitly before using a newer source bundle.
- Every destination is checked against the selected package, including existing filesystem
  links. Plans check all previous bytes before writing. Per-file replacement uses temporary
  siblings and rename; an ordinary write failure restores prior files. This is not a
  crash-atomic multi-file transaction and does not claim to synchronize with an editor that
  saves during installation.
- `list` reports implementation status honestly. Components without native implementations
  are refused. Installable components may still be `in_progress`; availability does not mark
  their visual/behavior parity gates complete or retire the App's previous component library.

These rules address source ownership and relocation at the root. Feature flags or a forwarding
facade would not meet the source-copying contract.

## Verification and regressions

`cargo test --release -p cargo-gfx-ui-shadcn` checks real dependency closure, lexical-safe
relocation, asset paths, source conflicts, idempotence, rollback and package discovery. Specific
regressions cover ordinary versus extended-length Windows paths, workspace backend inheritance,
non-default library crate types, and renderer type imports versus the renderer namespace.

The integration test invokes the actual Cargo external command in an independent workspace,
uses a custom namespace, adds Button/Card/Dialog and then every available native component,
compiles the consumer with `-D warnings`, and runs its native build/lifetime assertions.
The consumer builds the installed Message Scroller as an RTL transcript and checks its measured
scroll position, commands and visibility state. The test also checks that another workspace package
and locally modified source are preserved. A
separate reusable consumer target directory avoids waiting on the parent Cargo build lock.
The offline consumer compile expects the renderer's dependencies to be present in Cargo's
cache, as they are after building the full workspace. Platform shader-tool prerequisites are
shared with the normal renderer build.

## Includes inside macro bodies

Asset discovery and relocation traverse Rust token groups, including opaque macro bodies such as
thread_local declarations. Every literal include_bytes/include_str path resolves relative to its
original source file, must remain in bundled assets, and is then rewritten relative to the emitted
file. String literals that merely contain macro-looking text are untouched. This fixes the
AST-only visitor's missed nested includes, which left the copied currency provider without its
blob. Two failed-first macro regressions cover nested binary/text includes and escape rejection;
the existing independent source-copy consumer validates compilation and execution.
