# gfx_ui_shadcn

[English](README.md) · 简体中文

基于 shadcn/ui 的 Base UI 组件注册表，在 [gfx_ui](https://github.com/Jianqoq/gfx-ui) 上实现的原生 Rust 组件库。默认采用 Nova 样式、Neutral 配色和 Inter 字体，支持浅色与深色模式。

- **64 个可组合组件**覆盖控件、表单、浮层、导航和图表。Rust API 提供类型化状态与事件、键盘交互和原生辅助功能。
- **依赖组件库，或安装源码。** 可以直接导入组件，也可以用 CLI 将所选组件的源码、资源和许可证声明复制到应用中。
- **按组件查看验证结果。** 固定版本的 64 个组件均有 Windows 桌面验收记录，逐项列出已测试的行为和仍存在的差异。[组件清单](https://github.com/Jianqoq/gfx_ui_shadcn/blob/main/docs/parity.md#windows-desktop-inventory)

## 使用组件库

将 [gfx_ui_shadcn](https://crates.io/crates/gfx_ui_shadcn) 加入 `Cargo.toml`。

```toml
[dependencies]
gfx_ui_shadcn = { version = "0.1.0", features = ["dx12"] }
```

使用 Rust 1.101 或更高版本，并启用一个渲染后端。Windows 可选 `dx12` 或 `vulkan`，受支持的 Apple Silicon Mac 可用 `metal`。组件库以 `gfx_ui_shadcn::gfx_ui` 重新导出其固定版本的 SDK。

在组件的 `WidgetInit::init` 中，用构建上下文和主题配置按钮。

```rust
use gfx_ui_shadcn::button::{ButtonEvents, ButtonProps};

button.configure(
    ctx,
    &theme,
    ButtonProps { label: "Continue", ..Default::default() },
    ButtonEvents::default(),
)?;
```

在仓库根目录运行以下命令，查看原生窗口预览。在 Windows 上，如果 Tileink 找不到 DXC，请将 `TILEINK_NATIVE_DXC_PATH` 设为 `dxc.exe` 的路径。[原生预览截图](https://github.com/Jianqoq/gfx_ui_shadcn/blob/main/docs/screenshots/native-foundation.png)

```sh
cargo run --release --features dx12 --example buttons
cargo run --release --features dx12 --example dialogs
```

## 安装可编辑的源码

从 Git 安装独立的 CLI。

```sh
cargo install --git https://github.com/Jianqoq/gfx_ui_shadcn.git --locked cargo-gfx-ui-shadcn
cargo gfx-ui-shadcn add button card dialog
```

在应用的 Cargo 项目中运行 `add`。默认生成 `src/ui`，可以通过 `crate::ui::button::Button` 导入并直接编辑组件。[源码安装指南](https://github.com/Jianqoq/gfx_ui_shadcn/blob/main/docs/source-installer.md)

## 许可证

原创代码可按 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE) 使用。分发代码和资源时，请保留[上游声明](LICENSE)、资源许可和依赖声明。运行 `cargo gfx-ui-shadcn licenses` 可查看 CLI 内嵌的许可声明。[组件库依赖](licenses/rust-dependencies.txt) · [CLI 依赖](https://github.com/Jianqoq/gfx_ui_shadcn/blob/main/cli/THIRD_PARTY_NOTICES.txt)
