# Orbit -- Rust Dependencies

This document explains the dependencies currently listed in Orbit's
`Cargo.toml`.

## 1. `anyhow`

**Purpose:** Convenient error handling.

Rust functions often return a `Result<T, E>`, where `E` is the error
type. When a function calls several operations that can fail, those
operations may produce different error types.

`anyhow` provides a general-purpose error type, so application code can
propagate many kinds of errors without defining a custom error type for
every case.

```rust
use anyhow::Result;

fn read_config() -> Result<String> {
    let content = std::fs::read_to_string("config.json")?;
    Ok(content)
}
```

The `?` operator returns early if an operation fails.
`anyhow::Result<T>` makes it convenient to pass that error back to the
caller.

**Possible use in Orbit:** Reading project files, loading configuration,
and reporting errors during project discovery.

## 2. `gpui` (`gpui-ce`)

**Purpose:** Desktop application framework.

Your manifest declares the dependency under the name `gpui`, but its
actual package is `gpui-ce`:

```toml
gpui = {
    package = "gpui-ce",
    git = "https://github.com/gpui-ce/gpui-ce",
    rev = "96a5ecca405b288a0107eaa1c057d954db6a41be",
    default-features = false,
    features = ["hot-patching"]
}
```

GPUI provides the foundations for building a native desktop interface,
including windows, views, rendering, input, events, and application
state.

**Use in Orbit:** The main desktop application and its interface.

**Note:** This project uses the `gpui-ce` fork pinned to a specific Git
commit. Examples written for upstream GPUI may not match it exactly.

## 3. `gpui-kit`

**Purpose:** Reusable UI components for GPUI.

A component kit provides ready-made interface elements so you don't have
to implement every common control yourself. Depending on the kit, these
may include buttons, inputs, dialogs, menus, and other components.

**Use in Orbit:** Building the interface from reusable components.

Check the GPUI Kit documentation and version compatibility when
following examples, especially because this project uses the `gpui-ce`
fork.

## 4. `gpui_ce_platform`

**Purpose:** Platform-specific integration for the GPUI fork.

This dependency comes directly from the same `gpui-ce` Git repository
and commit. Your manifest enables additional features on Linux:

```toml
[target.'cfg(target_os = "linux")'.dependencies]
gpui_ce_platform = {
    git = "https://github.com/gpui-ce/gpui-ce",
    rev = "96a5ecca405b288a0107eaa1c057d954db6a41be",
    features = ["wayland", "x11"]
}
```

- **Wayland:** A modern display-server protocol commonly used on
  Linux.
- **X11:** The older, widely supported Linux window-system protocol.

**Use in Orbit:** Supporting the Linux desktop environment. This is
primarily framework/platform integration; ordinary application code
usually won't need to call it directly.

## 5. `serde`

**Purpose:** Serialization and deserialization framework.

- **Serialization** turns Rust data into a format that can be stored
  or transmitted.
- **Deserialization** turns stored or transmitted data back into Rust
  values.

Example:

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Project {
    name: String,
    path: String,
}
```

The `derive` feature lets Serde generate the trait implementations for
your struct.

**Use in Orbit:** Defining data models that can be saved to disk or
loaded from configuration files.

## 6. `serde_json`

**Purpose:** JSON support for Serde.

Serde defines the serialization framework; `serde_json` implements that
framework for JSON.

For example, Orbit can deserialize a `package.json` file into a Rust
struct:

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct PackageJson {
    name: String,
    version: String,
}

fn read_package_json(path: &str) -> anyhow::Result<PackageJson> {
    let contents = std::fs::read_to_string(path)?;
    let package = serde_json::from_str(&contents)?;
    Ok(package)
}
```

**Use in Orbit:** Reading JavaScript/TypeScript project metadata from
`package.json`, and potentially storing Orbit's own configuration as
JSON.

## 7. `io-surface` (macOS only)

**Purpose:** Bindings for Apple's IOSurface graphics API.

IOSurface supports sharing graphics buffers between processes and system
components. Your template includes this dependency only for macOS, with
the `link` feature, in connection with its hot-patching build setup.

**Use in Orbit:** Low-level graphics/platform integration used by the
framework. You probably won't need to use it directly in Orbit's
application logic.

---

## Quick reference

Dependency Main responsibility

---

`anyhow` Convenient error handling
`gpui` (`gpui-ce`) Desktop application framework
`gpui-kit` Reusable GPUI UI components
`gpui_ce_platform` Platform-specific GPUI integration
`serde` Serialization/deserialization framework
`serde_json` JSON support for Serde
`io-surface` macOS graphics-buffer integration

## Which ones will Orbit code use directly?

The most likely dependencies you'll use directly while implementing
Orbit's features are:

- `anyhow` for propagating and contextualizing errors.
- `serde` and `serde_json` for reading `package.json` and persisting
  app data.
- `gpui` and `gpui-kit` for the desktop UI.

`gpui_ce_platform` and `io-surface` are mainly platform/framework
integration dependencies. You generally shouldn't need to interact with
them while implementing the project scanner.

You don't need to learn every crate up front. Learn each one when the
project reaches the part that needs it.
