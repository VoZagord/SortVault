<div align="center">

<img src="assets/logo.png" alt="SortVault Logo" width="140" />

# SortVault

**Smart, safe, and fast GUI file organizer with an interactive folder tree and lock protection.**

[![Version](https://img.shields.io/badge/version-1.0.0-blue.svg)](Cargo.toml)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows-0078D6.svg?logo=windows)](installer/setup.iss)

</div>

---

## Overview

**SortVault** is a lightweight desktop file organizer written in **Rust** using `egui` / `eframe`. It helps you declutter messy folders and drives by automatically sorting files into customizable categories—while keeping your important directories safe with per-folder **lock protection**, **dry-run previews**, and built-in **OS/system directory guards**.

---

## Key Features

- **Interactive Folder Tree & Lock Protection**
  Inspect the directory tree directly inside the app and click the lock icon on any folder or file to exclude it from sorting.
- **Built-in System & Project Safety Guards**
  Automatically blocks or skips critical OS directories and sensitive folders so you never accidentally break your system or repositories:
  - **Windows:** `Windows`, `Program Files`, `Program Files (x86)`, `ProgramData`, `AppData`, `$RECYCLE.BIN`, `System Volume Information`, `Recovery`, `Boot`, `MSOCache`, `PerfLogs`
  - **Unix:** `/proc`, `/sys`, `/dev`, `/etc`, `/usr`, `/bin`, `/sbin`, `/lib`, `/lib64`, `/boot`, `/var`, `/run`
  - **Sensitive/Dev folders:** `.git`, `node_modules`, `tdata`
- **Dry-Run Preview Mode**
  Simulate the entire sorting plan and review every planned move before a single file is touched.
- **Flexible Categories & Custom Destinations**
  Enable or disable built-in categories, customize file extensions, route specific categories to custom target folders, or group everything into a `Sorted_Files` output subfolder.
- **Smart Conflict Resolution & Cross-Drive Moves**
  - Automatically rename duplicates (`file (1).ext`), skip existing files, or choose interactively.
  - Seamlessly moves files across different drives/filesystems (with automatic copy-and-remove fallback).
- **Multilingual & Themeable UI**
  - **4 languages:** English (`EN`), Ukrainian (`UA`), Russian (`RU`), and Chinese (`中文`)
  - **Dark & Light themes** with adjustable UI scaling
- **Optional Cleanup**
  Recursive subfolder scanning and optional removal of empty directories after sorting.

---

## Default Categories

| Category | Default Status | Example Extensions |
| :--- | :---: | :--- |
| **Video** | Enabled | `mp4`, `mkv`, `avi`, `mov`, `webm`, `wmv`, `flv` |
| **Photo** | Enabled | `jpg`, `jpeg`, `png`, `webp`, `gif`, `bmp`, `heic`, `raw` |
| **Executables** | Enabled | `exe`, `msi`, `bat`, `cmd`, `sh`, `appimage`, `dmg` |
| **Documents & Office** | Optional | `pdf`, `doc`, `docx`, `xls`, `xlsx`, `ppt`, `pptx`, `txt`, `md`, `csv`, `rtf` |
| **Archives & Images** | Optional | `zip`, `rar`, `7z`, `tar`, `gz`, `iso`, `img` |
| **Audio** | Optional | `mp3`, `wav`, `flac`, `aac`, `ogg`, `m4a` |
| **Code & Projects** | Optional | `rs`, `py`, `cpp`, `c`, `h`, `js`, `ts`, `html`, `css`, `json`, `toml`, `sql` |
| **3D, CAD & Design** | Optional | `stl`, `obj`, `fbx`, `blend`, `psd`, `ai`, `fig`, `dwg`, `dxf` |
| **Other** | Enabled | Any remaining file extensions |

---

## Building from Source

### Prerequisites

- [Rust toolchain](https://www.rust-lang.org/tools/install) (`cargo` & `rustc`, Edition 2021)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) *(optional, for building the Windows installer)*

### Run Tests & Build Release Binary

```powershell
cargo test
cargo build --release
```

The compiled executable will be available at:

```text
target\release\SortVault.exe
```

### Build Windows Installer (Inno Setup 6)

```powershell
ISCC.exe installer\setup.iss
```

The installer will be generated at:

```text
dist\SortVaultSetup.exe
```

The setup wizard supports **Ukrainian**, **Russian**, and **English**, with optional Desktop/Start Menu shortcuts and `PATH` registration.

---

## Project Structure

```text
SortVault/
├── assets/             # Application logo assets
├── installer/          # Inno Setup script, icon, and wizard bitmaps
├── src/
│   ├── main.rs         # Application entry point
│   ├── gui.rs          # egui/eframe interface & interactive folder tree
│   ├── sorter.rs       # File scanning, dry-run planning & cross-drive moving
│   ├── safety.rs       # System/sensitive directory protection & lock checks
│   ├── config.rs       # Persistent settings, categories & conflict policies
│   ├── drives.rs       # Drive detection
│   ├── i18n.rs         # Multi-language localization (EN / UA / RU / 中文)
│   └── error.rs        # Error types
├── build.rs            # Windows resource/icon embedding via winres
└── Cargo.toml          # Crate manifest (v1.0.0)
```

---

## License

Distributed under the **MIT License**. See [LICENSE](LICENSE) for more information.
