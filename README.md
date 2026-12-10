# File Sorter CLI (Rust)

Інтерактивний CLI-сортувальник файлів мовою Rust з меню в терміналі, підтримкою вибору дисків, налаштуванням категорій, `Dry-run` режимом та захистом системних директорій.

## Збірка

```powershell
cargo test
cargo build --release
```

Готовий файл буде у `target\release\file-sorter.exe`.

## Збірка інсталятора (Inno Setup 6)

```powershell
ISCC.exe installer\setup.iss
```

Готовий інсталятор: `dist\FileSorterSetup.exe`.
