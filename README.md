# gfx_ui_shadcn

English · [简体中文](README.zh-CN.md)

Native Rust components based on the shadcn/ui Base UI registry, built on [gfx_ui](https://github.com/Jianqoq/gfx-ui). The default theme is Nova / Neutral / Inter, with light and dark modes.

- **64 composable components** cover controls, forms, overlays, navigation, and charts. Their Rust APIs support typed state and events, keyboard interaction, and native accessibility.
- **Use the crate or own the source.** Import ready-to-use components or use the CLI to copy selected components, assets, and license notices into your app.
- **Check what matches.** The pinned registry has Windows desktop acceptance for all 64 components. Each component's record documents tested behavior and remaining differences. [Component inventory](docs/parity.md#windows-desktop-inventory)

## Use the library

Add this dependency to `Cargo.toml` once `gfx_ui_shadcn` 0.1.0 is available on crates.io.

```toml
[dependencies]
gfx_ui_shadcn = { version = "0.1.0", features = ["dx12"] }
```

Use Rust 1.101 or newer and select one backend feature. Use `dx12` or `vulkan` on Windows, or `metal` on supported Apple Silicon Macs. The crate re-exports its pinned SDK as `gfx_ui_shadcn::gfx_ui`. Before the crates.io release, use the pinned Git revision with access to the component library and its Git dependencies.

```sh
cargo add gfx_ui_shadcn --git https://github.com/Jianqoq/gfx_ui_shadcn.git --rev b732deb419a3f99fa1304a1ad828c6a441db3730 --features dx12
```

Configure a Button inside a widget's `WidgetInit::init` using its build context and theme.

```rust
use gfx_ui_shadcn::button::{ButtonEvents, ButtonProps};

button.configure(
    ctx,
    &theme,
    ButtonProps { label: "Continue", ..Default::default() },
    ButtonEvents::default(),
)?;
```

Run a native preview from this checkout. On Windows, set `TILEINK_NATIVE_DXC_PATH` to your `dxc.exe` if Tileink cannot find DXC. [Native preview](docs/screenshots/native-foundation.png)

```sh
cargo run --release --features dx12 --example buttons
cargo run --release --features dx12 --example dialogs
```

## Install editable source

Install the separate CLI from Git.

```sh
cargo install --git https://github.com/Jianqoq/gfx_ui_shadcn.git --locked cargo-gfx-ui-shadcn
cargo gfx-ui-shadcn add button card dialog
```

Run `add` in your app's Cargo project. It creates `src/ui` by default so you can import `crate::ui::button::Button` and edit the installed component. [Source installer guide](docs/source-installer.md)

## License

Original code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Keep the [upstream notices](LICENSE), asset terms, and dependency notices with redistributed code and assets. The CLI prints its bundled notices with `cargo gfx-ui-shadcn licenses`. [Library dependencies](licenses/rust-dependencies.txt) · [CLI dependencies](cli/THIRD_PARTY_NOTICES.txt)
