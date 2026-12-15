# g360-virgo

Gestor de escritorios virtuales para Windows. Es un port en Rust del upstream
[`henkman/virgo`](https://github.com/henkman/virgo) (antes `papplampe/virgo`),
distribuido bajo licencia MIT.

## Estado

| Funcion | Estado |
|---|---|
| 4 escritorios virtuales con iconos en el escritorio | Implementado |
| Menu de bandeja con salida de la aplicacion | Implementado |
| Atajos para escritorio anterior / siguiente | Implementado |
| Ventanas fijadas a un escritorio | Implementado |
| Hotkeys configurables por archivo INI | Implementado |
| Recuperacion del icono tras reiniciar Explorer | Implementado |

## Atajos por defecto

| Accion | Atajo |
|---|---|
| Cambiar al escritorio 1 | `ALT+1` |
| Cambiar al escritorio 2 | `ALT+2` |
| Cambiar al escritorio 3 | `ALT+3` |
| Cambiar al escritorio 4 | `ALT+4` |
| Cambiar al escritorio 1 (teclado numerico) | `ALT+NUMPAD1` |
| Cambiar al escritorio 2 (teclado numerico) | `ALT+NUMPAD2` |
| Cambiar al escritorio 3 (teclado numerico) | `ALT+NUMPAD3` |
| Cambiar al escritorio 4 (teclado numerico) | `ALT+NUMPAD4` |
| Mover la ventana activa al escritorio 1 | `CTRL+1` |
| Mover la ventana activa al escritorio 2 | `CTRL+2` |
| Mover la ventana activa al escritorio 3 | `CTRL+3` |
| Mover la ventana activa al escritorio 4 | `CTRL+4` |
| Mover la ventana activa al escritorio 1 (teclado numerico) | `CTRL+NUMPAD1` |
| Mover la ventana activa al escritorio 2 (teclado numerico) | `CTRL+NUMPAD2` |
| Mover la ventana activa al escritorio 3 (teclado numerico) | `CTRL+NUMPAD3` |
| Mover la ventana activa al escritorio 4 (teclado numerico) | `CTRL+NUMPAD4` |
| Escritorio anterior | `CTRL+ALT+LEFT` |
| Escritorio siguiente | `CTRL+ALT+RIGHT` |
| Fijar / desfijar la ventana activa | `ALT+P` |
| Activar / desactivar los atajos | `ALT+CTRL+SHIFT+S` |
| Salir de la aplicacion | `ALT+CTRL+SHIFT+Q` |

## Compilacion

Requisitos:

- Windows.
- Rust 1.77 o superior (instalado con [rustup](https://rustup.rs)).
- El target de 32 bits, para compilar el ejecutable x86:

```powershell
rustup target add i686-pc-windows-msvc
```

Compilacion y verificacion completa con un solo comando:

```powershell
.\scripts\verify.ps1
```

Con cargo puro, para generar los ejecutables release:

```powershell
cargo build --release --target x86_64-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
```

Los ejecutables quedan en:

- `target\x86_64-pc-windows-msvc\release\virgo.exe`
- `target\i686-pc-windows-msvc\release\virgo.exe`

## Verificacion

La suite automatizada contiene **66 tests** (17 unitarios y 49 de integracion),
ejecutados en los targets x64 e i686.

`.\scripts\verify.ps1` es el comando unico de verificacion del repo. En orden:

1. `cargo fmt --check`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo test --offline --locked --target x86_64-pc-windows-msvc`
4. `cargo test --offline --locked --target i686-pc-windows-msvc`
5. `cargo build --release --offline --locked --target x86_64-pc-windows-msvc`
6. `cargo build --release --offline --locked --target i686-pc-windows-msvc`
7. Validacion PE de ambos ejecutables (machine x64/x86 y subsystem GUI).
8. Smoke test: `virgo.exe --selftest` debe terminar con exit code 0 e imprimir
   `SELFTEST ok hotkeys=21 tray=ok`. En local valida R1.11: arranque, registro
   de hotkeys y creacion del icono de bandeja. En CI se usa `-SkipSmoke`
   porque el runner no tiene sesion interactiva; alli solo se validan
   compilacion y arranque.
9. `g360 audit .`: la auditoria del ecosistema; si la CLI global `g360` no esta
   instalada, el script emite un aviso claro y continua.

Para correr solo la suite de tests:

```powershell
cargo test
```

Los comandos cargo del script usan `--offline --locked`: no descargan nada y
usan exactamente las dependencias fijadas en `Cargo.lock`.

## Configuracion

El archivo de configuracion esta en:

```text
%APPDATA%\g360-virgo\config.ini
```

Solo se reconoce la seccion `[hotkeys]`. Cada linea define una accion con el
formato `clave = mod+mod+tecla`. Ejemplo:

```ini
[hotkeys]
switch_1 = alt+1
switch_1_numpad = alt+numpad1
move_1 = ctrl+1
move_1_numpad = ctrl+numpad1
prev = ctrl+alt+left
next = ctrl+alt+right
pin = alt+p
toggle = alt+ctrl+shift+s
quit = alt+ctrl+shift+q
```

Las claves canonicas son `switch_1` a `switch_4`, `switch_1_numpad` a
`switch_4_numpad`, `move_1` a `move_4`, `move_1_numpad` a `move_4_numpad`,
`prev`, `next`, `pin`, `toggle` y `quit`. Los modificadores admitidos son
`alt`, `ctrl`, `shift` y `win`; entre las teclas disponibles estan los digitos
`0-9`, `numpad0`-`numpad9`, las letras `a-z`, `left`, `right`, `f1`-`f12`,
`escape` y `space`. Una clave desconocida o un valor invalido se ignoran y se
mantiene el atajo por defecto.

## Creditos

- Upstream: [`henkman/virgo`](https://github.com/henkman/virgo), commit base
  `598cf8f` (master @ 2018-02-24).
- Licencia: MIT, Copyright (c) 2013 Michael Henke (ver `LICENSE` y `NOTICE`).
- `src/virgo.c` se conserva sin modificar como referencia del port.

## Limitaciones

- Solo funciona en Windows: el port usa la API de escritorio virtual de Win32.
- El numero de escritorios es 4 y es constante; no es configurable.
- Los atajos globales pueden chocar con otras aplicaciones. Cuando un atajo no
  se puede registrar, la aplicacion avisa y sigue viva.
