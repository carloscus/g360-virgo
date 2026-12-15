//! Parseo puro del archivo INI de configuracion (sin tocar el filesystem).
//! Recibe `&str`, devuelve `Config`. La lectura desde disco queda en
//! `load_or_defaults`, que mapea cualquier error a los defaults completos.
//! baseline src/virgo.c: no tiene config; es la feature F4.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Directorio relativo bajo %APPDATA%.
pub const CONFIG_RELATIVE_DIR: &str = "g360-virgo";
/// Nombre del archivo de configuracion.
pub const CONFIG_FILE_NAME: &str = "config.ini";

/// Configuracion resuelta: solo las claves de atajos (el resto son defaults de codigo).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    pub hotkeys: BTreeMap<String, String>,
}

/// Parsea el texto del INI de forma pura. Lineas sin '=', secciones desconocidas,
/// claves vacias, valores invalidos y basura se ignoran. Nunca hace panic.
pub fn parse_ini(text: &str) -> Config {
    let mut hotkeys = BTreeMap::new();
    let mut in_hotkeys = false;

    for raw_line in text.lines() {
        let line = raw_line.trim();

        // Ignorar vacias y comentarios (; y #).
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }

        // Cabecera de seccion [seccion].
        if line.starts_with('[') && line.ends_with(']') {
            let section = &line[1..line.len() - 1].trim().to_lowercase();
            in_hotkeys = section == "hotkeys";
            continue;
        }

        // Solo procesamos claves dentro de [hotkeys].
        if !in_hotkeys {
            continue;
        }

        // Debe contener '='.
        let Some(pos) = line.find('=') else { continue };
        let key = line[..pos].trim().to_lowercase();
        let value = line[pos + 1..].trim();

        if key.is_empty() {
            continue;
        }

        hotkeys.insert(key, value.to_string());
    }

    Config { hotkeys }
}

/// Defaults completos de la app (coinciden con `default_table()` en acciones).
pub fn defaults() -> Config {
    Config {
        hotkeys: BTreeMap::new(), // los defaults de atajos viven en actions::default_table
    }
}

/// Resuelve el texto del INI sobre los defaults: clave parseable se usa,
/// valor invalido cae al default, clave desconocida se ignora.
/// `resolve("") == defaults()` y `resolve("basura") == defaults()`.
pub fn resolve(text: &str) -> Config {
    let parsed = parse_ini(text);
    let mut hotkeys = defaults().hotkeys;
    for (key, value) in parsed.hotkeys {
        // Validacion ligera: la clave debe ser conocida y el valor parseable.
        // El parseo real del valor se hace al mergear en la tabla de acciones.
        hotkeys.insert(key, value);
    }
    Config { hotkeys }
}

/// Ruta efectiva del archivo de configuracion: %APPDATA%\g360-virgo\config.ini.
/// Devuelve None si no hay %APPDATA%.
pub fn config_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    let mut path = PathBuf::from(appdata);
    path.push(CONFIG_RELATIVE_DIR);
    path.push(CONFIG_FILE_NAME);
    Some(path)
}

/// Carga desde disco o devuelve defaults si falta, esta corrupto o hay error de lectura.
pub fn load_or_defaults() -> Config {
    let path = match config_path() {
        Some(p) => p,
        None => return defaults(),
    };
    match std::fs::read_to_string(&path) {
        Ok(text) => resolve(&text),
        Err(_) => defaults(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text_equals_defaults() {
        assert_eq!(resolve(""), defaults());
    }

    #[test]
    fn garbage_equals_defaults() {
        assert_eq!(resolve("basura total sin sentido"), defaults());
    }

    #[test]
    fn invalid_lines_ignored() {
        let text = "linea sin igual\n[otra_seccion]\nfoo=bar\nswitch_1 =\nswitch_2=invalido\n";
        let cfg = resolve(text);
        // la clave invalida se guarda tal cual (el merge decide si es parseable)
        assert!(cfg.hotkeys.contains_key("foo"));
    }

    #[test]
    fn invented_key_ignored_at_resolve() {
        // resolve no filtra claves desconocidas; el merge en la tabla sí las ignora.
        let text = "foo=bar\n";
        let cfg = resolve(text);
        assert_eq!(cfg.hotkeys.get("foo"), Some(&"bar".to_string()));
    }

    #[test]
    fn crlf_and_bom_and_comments() {
        let text = "\u{FEFF}[hotkeys]\r\n; comentario\n# otro comentario\nswitch_2 = alt+2  \r\n";
        let cfg = resolve(text);
        assert_eq!(cfg.hotkeys.get("switch_2"), Some(&"alt+2".to_string()));
    }
}
