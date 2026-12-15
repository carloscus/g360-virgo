# AGENTS.md - g360-virgo

## Verificacion

Un solo comando deja el repo listo y verifica que todo este en verde:

`.\scripts\verify.ps1`

- Stack: rust (cargo)
- Tests: cargo test
- Build: cargo build --release

## Estructura

- `src/ffi/` - declaraciones FFI de Win32 (la unica capa con `unsafe`)
- `src/windows.rs` - contenedor de ventanas
- `src/desktops.rs` - logica de escritorios sobre el trait `Os`
- `src/hotkeys.rs`, `src/actions.rs` - atajos y tabla de acciones
- `src/config.rs` - parseo del INI de configuracion
- `src/tray.rs` - icono de bandeja y menu
- `src/app.rs` - ciclo de vida y message loop
- `tests/` - suites A a E (integracion) y unitarios en el modulo

## Convenciones

- Cero dependencias externas: las APIs de Win32 se declaran a mano en `src/ffi/`.
- Tests con `cargo test`; el harness corre en los dos targets (x64 e i686).
- Comentarios que expliquen el POR QUE, no el QUE.
- Todo `unsafe` confinado a `src/ffi/`, con el motivo.
- `src/virgo.c` es el baseline de upstream: NO se modifica. Es la referencia del port.

## Variables de entorno

- Ninguna. La configuracion vive en `%APPDATA%\g360-virgo\config.ini`.

## Reglas de este repo

- Autosuficiente: `git clone` + `.\scripts\verify.ps1` deja los tests en verde, sin red.
- Tests honestos: nada de `#[ignore]`, nada de asserts triviales.
- Sin paths de tu maquina, sin secretos.
- Evidencia: al entregar, reportar el comando exacto y su salida.
