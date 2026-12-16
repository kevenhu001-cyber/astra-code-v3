<div align="center">

<h1>
  <svg viewBox="0 0 29 5" width="174" height="30" role="img" aria-label="ASTRA" style="max-width: 100%">
    <path fill="#f97316" d="M1 0h3v1h-3zM0 1h1v1h-1zM4 1h1v1h-1zM0 2h1v1h-1zM4 2h1v1h-1zM0 3h5v1h-5zM0 4h1v1h-1zM4 4h1v1h-1zM6 0h5v1h-5zM6 1h1v1h-1zM6 2h5v1h-5zM10 3h1v1h-1zM6 4h5v1h-5zM12 0h5v1h-5zM14 1h1v4h-1zM18 0h4v1h-4zM18 1h1v1h-1zM22 1h1v1h-1zM18 2h4v1h-4zM18 3h1v1h-1zM22 3h1v1h-1zM18 4h1v1h-1zM22 4h1v1h-1zM24 0h4v1h-4zM24 1h1v1h-1zM28 1h1v1h-1zM24 2h1v1h-1zM28 2h1v1h-1zM24 3h5v1h-5zM24 4h1v1h-1zM28 4h1v1h-1z"/>
  </svg>
  <br>
  Astra (<code>astra</code>)
</h1>

**Astra** is a terminal-based AI coding agent. It runs as a
full-screen TUI that understands your codebase, edits files, executes shell
commands, searches the web, and manages long-running tasks — interactively,
headlessly for scripting/CI, or embedded in editors via the Agent Client
Protocol (ACP).

[Installing the released binary](#installing-the-released-binary) ·
[Building from source](#building-from-source) ·
[Documentation](#documentation) ·
[Repository layout](#repository-layout) ·
[Development](#development) ·
[Contributing](#contributing) ·
[License](#license)

**[Download Astra from GitHub Releases](https://github.com/kevenhu001-cyber/astra-code-v3/releases/latest)**

This repository contains the Rust source for the `astra` CLI/TUI and its agent
runtime. It is synced periodically from the Astra monorepo.

A small `SOURCE_REV` file at the root records the full monorepo commit SHA
for the version of the code present in this tree.

</div>

---

## Installing the released binary

Prebuilt binaries are published for macOS (Intel and Apple Silicon),
Linux (x86-64 and ARM64), and Windows (x86-64; Windows 11 ARM64 uses x64
emulation). The commands below resolve the latest complete GitHub Release
and verify the downloaded archive against its SHA-256 checksum.

**macOS / Linux (Terminal)**

```sh
curl -fsSL https://raw.githubusercontent.com/kevenhu001-cyber/astra-code-v3/main/site/install/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/kevenhu001-cyber/astra-code-v3/main/site/install/install.ps1 | iex
```

Or install graphically with the Windows Installer package
([`astra-x86_64-pc-windows-msvc.msi`](https://github.com/kevenhu001-cyber/astra-code-v3/releases/latest/download/astra-x86_64-pc-windows-msvc.msi)):
double-click it, and remove it later from Windows Settings. The MSI installs
into `C:\Program Files\Astra Code`, adds a Start Menu shortcut, and registers
itself for uninstall. Do not run both installers at once — pick one.

After installation, open a new terminal and run `astra --version` to verify.

Run `astra` to configure a provider on first launch (no account needed).
See the [latest release and changelog](https://github.com/kevenhu001-cyber/astra-code-v3/releases/latest)
for the current version, checksums, and direct downloads. The build workflow
automatically publishes the release after all five platform archives and the
Windows MSI have been built and verified.

## Uninstalling

To remove Astra, run the matching uninstall one-liner. The default behaviour
is **safe and non-destructive** — it removes the binary and the
installer-managed `PATH` entry, but leaves your config and sessions
(`~/.astra`) intact. Add `--purge` (`-Purge` on PowerShell) to also wipe the
user data directory.

```sh
# macOS / Linux / Git Bash
curl -fsSL https://raw.githubusercontent.com/kevenhu001-cyber/astra-code-v3/main/site/install/uninstall.sh | sh
# or, to also remove ~/.astra:
curl -fsSL https://raw.githubusercontent.com/kevenhu001-cyber/astra-code-v3/main/site/install/uninstall.sh | sh -s -- --purge
```

```powershell
# Windows PowerShell
irm https://raw.githubusercontent.com/kevenhu001-cyber/astra-code-v3/main/site/install/uninstall.ps1 | iex
# or, to also remove the user data directory:
irm https://raw.githubusercontent.com/kevenhu001-cyber/astra-code-v3/main/site/install/uninstall.ps1 | iex -Purge
```

Add `--dry-run` (`-DryRun` on PowerShell) to preview what would be removed
without changing anything. The uninstaller is idempotent — running it again
on a clean system is a no-op.

## Building from source

Requirements:

- **Rust** — the toolchain is pinned by [`rust-toolchain.toml`](rust-toolchain.toml);
  `rustup` installs it automatically on first build.
- **[DotSlash](https://dotslash-cli.com)** — required so hermetic tools under
  [`bin/`](bin/) (notably [`bin/protoc`](bin/protoc)) can download and run.
  Install it and ensure `dotslash` is on your `PATH` **before** building:

  ```sh
  cargo install dotslash
  # or: prebuilt packages — https://dotslash-cli.com/docs/installation/
  /usr/bin/env dotslash --help   # sanity check
  ```

- **protoc** — proto codegen resolves [`bin/protoc`](bin/protoc) via DotSlash,
  or falls back to a `protoc` on `PATH` / `$PROTOC`.
- macOS and Linux are supported build hosts; Windows builds are best-effort
  and not currently tested from this tree.

```sh
cargo run -p xai-grok-pager-bin              # build + launch the TUI
cargo build -p xai-grok-pager-bin --release  # release binary: target/release/astra
cargo check -p xai-grok-pager-bin            # fast validation
```

The binary artifact is named `astra`. Run it to start the provider setup
TUI on first launch — **no Astra account or browser login is required**.
Choose a provider, save its API key, then add one or more models. Reopen a
saved provider to manage its model list without entering the key again. The public
[models.dev](https://models.dev/) directory (Ctrl+D) fills compatible
provider endpoints and models; custom URLs and manually entered model IDs
also work offline. Run `astra configure` at any time, or `/connect` in an
existing session (restart after saving). Ctrl+P opens saved providers; Ctrl+R
removes enabled models without deleting the provider. See the
[provider configuration guide](crates/codegen/xai-grok-pager/docs/user-guide/02-authentication.md).

## Documentation

The user guide ships with the pager crate:
[`crates/codegen/xai-grok-pager/docs/user-guide/`](crates/codegen/xai-grok-pager/docs/user-guide/)
— getting started, keyboard shortcuts, slash commands, configuration, theming,
MCP servers, skills, plugins, hooks, headless mode, sandboxing, and more.

## Repository layout

| Path | Contents |
|------|----------|
| `crates/codegen/xai-grok-pager-bin` | Composition-root package; builds the `astra` binary |
| `crates/codegen/xai-grok-pager` | The TUI: scrollback, prompt, modals, rendering |
| `crates/codegen/xai-grok-shell` | Agent runtime + leader/stdio/headless entry points |
| `crates/codegen/xai-grok-tools` | Tool implementations (terminal, file edit, search, ...) |
| `crates/codegen/xai-grok-workspace` | Host filesystem, VCS, execution, checkpoints |
| `crates/codegen/...` | The rest of the CLI crate closure (config, MCP, markdown, sandbox, ...) |
| `crates/common/`, `crates/build/`, `prod/mc/` | Small shared leaf crates pulled in by the closure |
| `third_party/` | Vendored upstream source (Mermaid diagram stack) — see below |

> [!IMPORTANT]
> The root `Cargo.toml` (workspace members, dependency versions, lints,
> profiles) is **generated** — treat it as read-only. Prefer editing per-crate
> `Cargo.toml` files.

## Development

```sh
cargo check -p <crate>        # always target specific crates; full-workspace builds are slow
cargo test -p xai-grok-config # per-crate tests
cargo clippy -p <crate>       # lint config: clippy.toml at the repo root
cargo fmt --all               # rustfmt.toml at the repo root
```

## Contributing

> [!NOTE]
> External contributions are not accepted. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## License

First-party code in this repository is licensed under the **Apache License,
Version 2.0** — see [`LICENSE`](LICENSE).

Third-party and vendored code remains under its original licenses. See:

- [`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES) — crates.io / git dependencies,
  bundled UI themes, and **in-tree source ports** (including openai/codex and
  sst/opencode tool implementations)
- [`crates/codegen/xai-grok-tools/THIRD_PARTY_NOTICES.md`](crates/codegen/xai-grok-tools/THIRD_PARTY_NOTICES.md)
  — crate-local notice for the codex and opencode ports (license texts +
  Apache §4(b) change notice)
- [`third_party/NOTICE`](third_party/NOTICE) — vendored Mermaid-stack index

