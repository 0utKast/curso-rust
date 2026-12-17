# Diario Episódico — `codigo_y_toolchain` (Curso de Rust (C/C++ a Produccion 2026))

Descubrimientos técnicos verificados y trampas semánticas del ámbito `codigo_y_toolchain`.

---

## [RUST-EP-001] Toolchain Rust 2024 autocontenido en Windows mediante x86_64-pc-windows-gnu y rust-lld
- **Estado:** `VERIFIED`
- **Fecha:** `2026-12-17`
- **Ámbito:** `codigo_y_toolchain`
- **Entorno / Herramientas:** `Windows 11, sin Visual Studio / MSVC Build Tools ni Windows SDK instalados`
- **Ocurrencias:** `1`
- **Regla Promovida:** `Ninguna`
- **Síntoma / Log Exacto:** Falta MSVC link.exe / Windows SDK en el sistema al preparar el toolchain Rust 2024.
- **Trampa Semántica (Hipótesis Descartadas):** Asumir que rustup en Windows funciona de inmediato con el target msvc por defecto o intentar instalar MSVC Build Tools cuando el objetivo es codigo Rust puro y edition 2024.
- **Causa Raíz:** La maquina carece de link.exe/cl.exe y Windows Kits, por lo que el target por defecto x86_64-pc-windows-msvc no puede enlazar binarios nativos sin instalar ~4-7 GB de Visual Studio Build Tools.
- **Solución Determinista:** Instalar Rustup con --default-host x86_64-pc-windows-gnu --default-toolchain stable (rustc 1.100.1) que incluye rust-lld y librerias MinGW-w64 autocontenidas, y anteponer %USERPROFILE%\.cargo\bin al PATH en cada sesion hasta reiniciar terminales. Verificar con cargo run, cargo test y cargo clippy --all-targets -- -D warnings.
- **Evidencia de Verificación (Provenance):** rustc 1.100.1 + cargo 1.100.1 + clippy 0.1.100 en proyectos/ep049_lifetimes_y_rust_2024: cargo run OK, 7/7 integration tests OK, cargo clippy -D warnings OK (exit_code=0).
