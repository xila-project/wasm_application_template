<h1>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/brand/header-dark.svg">
  <img src=".github/brand/header-light.svg" alt="Xila WebAssembly app template — A Rust starter for your first Xila application." width="1280">
</picture>
</h1>

[Documentation](https://www.xila.dev/docs/) ·
[Try Xila](https://platforms.xila.dev/) ·
[Community](https://matrix.to/#/#xila:anneraud.fr)

[![vulnerabilities](https://vulnerabilities.xila.dev/badges/fd85d38863c4fb58de5fb2bbec143ef7.svg)](https://vulnerabilities.xila.dev/public/0778c05f0afea4ec05f2b0be46f704e4)

Build your first **Rust WebAssembly (WASM) application for [Xila](https://github.com/xila-project/applications)**. This lightweight starter follows the same `wasm32-wasip1` target and guest-crate setup used by Xila's built-in applications, without relying on an unpublished SDK package.

Use this repository as a GitHub template to build a WebAssembly application package for Xila.

The starter opens a window with a label and a button. Each press of the button updates the label. The [first application tutorial](https://www.xila.dev/tutorials/first-application/) goes from this template to the running application on a desktop computer.

The starter needs a screen. It runs in the browser demonstration, in the Linux
runtime with a window and on a board with a screen. It does not start on a
board without a screen, for example a generic ESP32 board. The
[hardware page](https://www.xila.dev/hardware/) shows the boards that have a
screen. For a board without a screen,
[build a console application](#build-a-console-application).

## Requirements

- [Rustup](https://www.rust-lang.org/tools/install) with Cargo
- A C compiler and `libclang`. The guest SDK reads the LVGL headers to generate the graphics functions. On Debian and Ubuntu, install `build-essential` and `libclang-dev`.
- Git access to the [Xila Applications repository](https://github.com/xila-project/applications)

The template was built on Linux. Other host systems were not tested.

Rustup reads `rust-toolchain.toml` to select Rust 1.100.0 and install the
`wasm32-wasip1` target.

## Create your application

1. Select **Use this template** on GitHub, or clone this repository directly.
2. Set your package identifier and version in `[package.metadata.xila]` in
   `Cargo.toml`. If you rename the Cargo package, update `artifact` and the guest
   path in `shortcuts/main.json`.
3. Update the package description and the window in `src/main.rs`. The
   application name and icon are in `src/main.rs` (the running application) and
   in `shortcuts/main.json` (the launcher).
4. Replace the Xila branding: the header images in `.github/brand/` referenced
   by the `<picture>` block at the top of this README, the footer between
   `<!-- xila:footer:start -->` and `<!-- xila:footer:end -->`, and the
   copyright holder in `LICENSE`.

This template uses the Applications revision recorded in `Cargo.lock`. The `lvgl-rust-sys` build dependency in `Cargo.toml` only selects the LVGL configuration that the guest SDK reads; the module contains no LVGL code. The guest SDK is the [`xila-wasm`](https://github.com/xila-project/applications/tree/main/executables/wasm) Cargo package in [Xila Applications](https://github.com/xila-project/applications). Run `cargo update -p xila-wasm` to refresh its locked revision.

In this repository, the `SDK` workflow runs each week. It fails when the guest
SDK no longer updates or builds, or when the locked SDK imports a function that
the current SDK does not import. The current Xila can then refuse the module.
It does not run in a repository that you made from this template.

## Build on GitHub

The `CI` workflow builds the application on GitHub. You need no Rust toolchain
and no Linux computer.

1. Select **Use this template** and create your repository.
2. Edit `src/main.rs` on GitHub and commit the change to `main`.
3. Open the **Actions** tab, then open the `CI` run of your commit. Wait until
   it succeeds. A compiler warning fails the build.
4. Under **Artifacts**, download `webassembly-application`. GitHub needs an
   account for the download.
5. Extract the `.zip` file. It contains `xila-wasm-app.wasm`.
6. Open the [browser demonstration](https://www.xila.dev/demonstration/) and log
   in. Open the Help panel, choose the file, and select
   **Run in developer mode**. Close the Help panel to see the window.

## Build and install a package

Install the package builder on your host.

```sh
cargo install --locked --git https://github.com/xila-project/package_manager xila-package-builder
```

From the project directory, build an unsigned package for local development.

```sh
xila-package build .
```

The result is `target/example.xila.wasm-app-0.1.0.xpk`. Copy it to Xila and
run the following command in Xila's shell.

```sh
sudo package install /temporary/example.xila.wasm-app-0.1.0.xpk --allow-untrusted
```

To build a signed package, generate a key pair once outside the project.
Build with the private seed and choose a different output path.

```sh
xila-package key generate ../private.seed ../developer.pub
xila-package build . --signing-key ../private.seed --output target/signed.xpk
```

Copy the package and public key to Xila. Keep the private seed on the host.
Install with `sudo package install /temporary/signed.xpk --public-key /temporary/developer.pub`.
Open the application drawer and select **Xila Wasm App**.

## How the application works

`src/main.rs` checks the graphics interface with `require_graphics`, creates a
window with a label and a button, and then waits for window events.
`wait_for_window_event` suspends the application until an event arrives, so an
idle application uses no CPU time. The loop updates the label after a click on
the button and returns when Xila asks the window to close.

The graphics functions are `unsafe` because they take raw pointers. Pass only
NUL-terminated strings and handles that a graphics call returned. See the
[`xila-wasm` documentation](https://github.com/xila-project/applications/blob/main/executables/wasm/README.md)
for the supported calls and their limits.

The headless runtime (`ghcr.io/xila-project/xila-runtime`) has no display, so
this application cannot run there.

### Build a console application

A console application prints text and opens no window. To make one:

1. In `src/main.rs`, replace the `application` module and both `main` functions:

   ```rust
   #[cfg(target_arch = "wasm32")]
   fn main() {
       // Mark the guest SDK as used until the application calls into it.
       use wasm as _;
       println!("Hello from your Xila WebAssembly app!");
   }

   #[cfg(not(target_arch = "wasm32"))]
   fn main() {
       println!("Build this app for wasm32-wasip1 to run it in Xila.");
   }
   ```

2. In `Cargo.toml`, remove the `graphics` feature of `xila-wasm` and the
   `[build-dependencies]` table.
3. In `build.rs`, remove `use lvgl_rust_sys as _;` and its comment.
4. In `shortcuts/main.json`, set `terminal` to `true`.
5. Run `cargo build --release` and commit the updated `Cargo.lock`.

The console application needs no `libclang`.

## Size

The release module of the graphical starter is 42,772 bytes, and the console
application is 37,479 bytes (Rust 1.100.0, 30 December 2026). The
`release` profile in `Cargo.toml` uses `opt-level = "s"`, link-time
optimization and `strip`.

The template keeps this plain build. As decided in
[applications issue #402](https://github.com/xila-project/applications/issues/402),
it does not enable the size options of the bundled Xila applications by default,
because they require unstable compiler options and the `rust-src` component, and
they remove panic messages.

### Optional size options of the bundled guests

The bundled Xila applications rebuild the standard library for size, abort on
panic without a message, and run Binaryen's `wasm-opt` (see
[`tools/build_applications.sh`](https://github.com/xila-project/applications/blob/main/tools/build_applications.sh)
in `xila-project/applications`). You can run the same Cargo options on this
template:

```sh
rustup component add --toolchain 1.100.0 rust-src
RUSTC_BOOTSTRAP=1 \
RUSTFLAGS="-Zunstable-options -Cpanic=immediate-abort" \
cargo build --locked --release --target wasm32-wasip1 \
  -Zbuild-std=std,panic_abort -Zbuild-std-features=optimize_for_size
```

This command writes `target/wasm32-wasip1/release/xila-wasm-app.wasm`. Pass
`--target wasm32-wasip1` so `RUSTFLAGS` does not apply to host build scripts.
The linker settings in `build.rs` still apply.

The bundled build also runs `wasm-opt` on the output module (install Binaryen
separately):

```sh
module="target/wasm32-wasip1/release/xila-wasm-app.wasm"
wasm-opt -Oz \
  --strip-debug \
  --strip-dwarf \
  --strip-producers \
  --enable-mutable-globals \
  --enable-sign-ext \
  --enable-nontrapping-float-to-int \
  --enable-multivalue \
  --enable-bulk-memory \
  --enable-reference-types \
  --enable-tail-call \
  --enable-extended-const \
  --enable-custom-page-sizes \
  "$module" -o "$module.optimized"
mv -- "$module.optimized" "$module"
```

Keep the enabled proposals aligned with the Xila host runtime. If you link with
`--page-size=1`, pass `--enable-custom-page-sizes`.

**Measured savings.** These options were not measured on this template guest.
The bundled guests were measured on 8 December 2026 with Rust 1.97.0 and
`wasm-opt` 133
([decision 0036](https://github.com/xila-project/applications/blob/main/documentation/decisions/0036-standard-library-for-size-and-immediate-abort.md)
in `xila-project/applications`):

- Both Cargo options together reduced the seven seeded guests from 692,644 to
  511,722 bytes (-180,922 bytes, 26 percent). They reduced all ten measured
  guests from 1,211,249 to 918,339 bytes (-292,910 bytes, 24 percent).
- `-Zbuild-std=std,panic_abort -Zbuild-std-features=optimize_for_size` alone
  kept panic messages and saved 31,880 bytes (4.6 percent) across the seven
  seeded guests.
- Adding `-Cpanic=immediate-abort` saved the remaining 149,042 bytes across
  the seven seeded guests.

The separate saving of `wasm-opt` was not measured in that comparison, because
both runs used `wasm-opt` 133.

**Tradeoffs.** If you enable these options, you accept these costs:

- **Unstable options.** `-Zbuild-std`, `-Zbuild-std-features`,
  `-Zunstable-options` and `-Cpanic=immediate-abort` are nightly-only options.
  `RUSTC_BOOTSTRAP=1` lets the pinned Rust 1.100.0 toolchain accept them. A
  Rust update can change or break these options.
- **Extra component.** The toolchain requires `rust-src`, which
  `rust-toolchain.toml` does not list.
- **No panic message.** With `-Cpanic=immediate-abort`, any panic (including a
  failed `unwrap`, `expect` or `assert!`) traps without a message or source
  location. The runner writes `UnreachableCodeReached` to standard error and
  exits with status 1. To restore panic messages while debugging, run
  `cargo build --locked --release --target wasm32-wasip1`.
- **Replaced `RUSTFLAGS`.** Setting `RUSTFLAGS` replaces flags from the
  environment or user Cargo configuration.
- **Standard library algorithms.** `optimize_for_size` selects smaller
  algorithms (for example for sorting and number formatting). Its effect on
  CPU time was not measured.

## WebAssembly build settings

The build script, `build.rs`, links the guest with 1-byte linear memory pages
and a 32 KiB stack, the settings of Xila's built-in applications. The initial
linear memory is then the stack plus the application's data, instead of a
multiple of 64 KiB plus Rust's default 1 MiB stack. The stack comes first in
memory, so an overflow stops the application with an out-of-bounds memory
access trap; raise `-zstack-size` in `build.rs` if your application recurses
deeply or keeps large buffers on the stack.

The linker also passes `--max-memory=65536` in `build.rs`, so every board gives
the same guest the same 64 KiB maximum for its linear memory (one 1-byte page
each). The starter guest measures 39,168 bytes of initial memory, which leaves
about 26 KiB of headroom. Raise the value in `build.rs` when your application
needs more memory; a guest whose initial memory exceeds its declared maximum
does not start. Inspect the memory section of the built module to check the
limits:

```sh
wasm-tools print target/wasm32-wasip1/release/xila-wasm-app.wasm | grep memory
```

1-byte pages use the WebAssembly custom page sizes proposal. If you target a
Xila runtime that does not support it, change `--page-size=1` to
`--page-size=65536` in `build.rs`. If you run Binaryen's `wasm-opt` on the
guest, pass `--enable-custom-page-sizes`. Any guest code that calls
`memory.size` or `memory.grow` uses the linked page size as its unit.

Cargo writes the intermediate binary to
`target/wasm32-wasip1/release/xila-wasm-app.wasm`.

To check the WebAssembly app without producing an optimized binary, run:

```sh
cargo check
```

## Development

**Rust version.** Use Rust 1.100.0 for development and CI builds and declare 1.100
as the MSRV (`rust-version`), following the esp-rs Xtensa toolchain base. Use
only language features and `std` or `core` APIs available in Rust 1.100. Raise
the version only when esp-rs publishes a new base, and update every Xila
repository together. Rust native executables that use `build-std` use a
separate nightly toolchain ([xila-project/core#687](https://github.com/xila-project/core/issues/687)).

## GitHub template repository

Repository maintainers can enable the template button in GitHub: open **Settings → General**, check **Template repository**, and save. Once enabled, visitors can select **Use this template** to create a new repository with their own history.

## Learn more

- [Xila Applications](https://github.com/xila-project/applications)
- [`xila-wasm` guest SDK](https://github.com/xila-project/applications/tree/main/executables/wasm)
- [Xila built-in WASM applications](https://github.com/xila-project/applications/tree/main/executables)
- [Rust WebAssembly documentation](https://rustwasm.github.io/docs/book/)

## License

This template is released under the [MIT License](LICENSE), except the `.github/brand/` header assets, which are covered by their own notice. Applications created from it may use any license.

<!-- xila:footer:start -->

---

Part of **[Xila](https://www.xila.dev/)** ·
[Repositories](https://github.com/xila-project) ·
[Community](https://matrix.to/#/#xila:anneraud.fr)

Special thanks to [Martin Legand](https://www.behance.net/martinlegand) for generously designing the Xila logo.

<!-- xila:footer:end -->
