//! Orquestador de la aplicacion: estado, init/deinit/run y el message loop.
//! Une `Desktops` (logica), `Tray` (bandeja), la tabla de acciones y los hotkeys.
//! baseline src/virgo.c:247-323 (virgo_init, virgo_deinit, message loop).

use crate::actions::{ActionId, ActionSpec};
use crate::config::load_or_defaults;
use crate::desktops::{execute_action, DeskResult, Desktops, Os};
use crate::ffi::{
    create_window_ex_w, def_window_proc_w, dispatch_message_w, get_message_w, register_class_w,
    register_window_message, to_wide, translate_message, HINSTANCE, HWND, MSG, WM_HOTKEY,
};
use crate::hotkeys::Mods;
use crate::tray::{Tray, WM_TRAYICON};
use crate::windows::NativeWindow;

/// Resultado de `run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunResult {
    Ok,
    Quit(u32),
}

/// Hilo de ejecucion de la app. `Os` es `RealOs` en produccion y un fake en pruebas.
pub struct App<O: Os> {
    desktops: Desktops<O>,
    tray: Tray,
    table: Vec<ActionSpec>,
    taskbar_created_msg: u32,
}

impl<O: Os> App<O> {
    /// Crea la app con el SO dado, cargando la configuracion y creando el icono de bandeja.
    pub fn new(os: O, h_wnd: HWND, h_instance: HINSTANCE) -> Result<Self, AppError> {
        let cfg = load_or_defaults();
        let table = default_table_with_ini(&cfg);

        let tray = Tray::new(h_wnd, h_instance).map_err(|_| AppError::Tray)?;

        let taskbar_created_msg =
            register_window_message(&to_wide(crate::tray::TASKBAR_CREATED_MSG));

        // Registro inicial de hotkeys (nunca mata el proceso: fix B-05).
        let mut desktops = Desktops::new(os);
        let failed = register_table_hotkeys(desktops.os_mut(), &table);
        if !failed.is_empty() {
            let ids: Vec<String> = failed.iter().map(|i| i.to_string()).collect();
            desktops.os_mut().notify(
                "Virgo",
                &format!("Hotkeys sin registrar: {}", ids.join(", ")),
            );
        }

        Ok(Self {
            desktops,
            tray,
            table,
            taskbar_created_msg,
        })
    }

    /// Bucle principal de mensajes. Retorna cuando se recibe WM_QUIT o la accion Quit.
    pub fn run(&mut self) -> RunResult {
        loop {
            let mut msg: MSG = unsafe { std::mem::zeroed() };
            if !get_message_w(&mut msg, 0) {
                break;
            }

            if msg.message == WM_HOTKEY {
                let id = msg.w_param as u32;
                if let Some(action_id) = find_action_id(&self.table, id) {
                    let action = self
                        .table
                        .iter()
                        .find(|s| s.id == action_id)
                        .unwrap()
                        .action;
                    match execute_action(&mut self.desktops, action) {
                        DeskResult::Quit => return RunResult::Quit(0),
                        DeskResult::Ok => {}
                    }
                }
                continue;
            }

            if msg.message == self.taskbar_created_msg {
                // fix B-08: recupera el icono y re-registra los hotkeys.
                let _ = self.tray.recover();
                let failed = register_table_hotkeys(self.desktops.os_mut(), &self.table);
                if !failed.is_empty() {
                    let ids: Vec<String> = failed.iter().map(|i| i.to_string()).collect();
                    self.desktops.os_mut().notify(
                        "Virgo",
                        &format!("Hotkeys sin registrar: {}", ids.join(", ")),
                    );
                }
                continue;
            }

            if msg.message == WM_TRAYICON {
                // Notificacion de bandeja: se gestiona en el menu; reenviar al loop.
                continue;
            }

            translate_message(&msg);
            dispatch_message_w(&msg);
        }

        RunResult::Ok
    }

    /// Desinicializa: muestra todas las ventanas y elimina el icono de bandeja.
    pub fn deinit(&mut self) {
        // Colectamos los HWND primero para no mantener un borrow inmutable de
        // `self.desktops` mientras llamamos a `os_mut()` (mutable).
        let mut hwnds: Vec<NativeWindow> = Vec::new();
        for d in 0..crate::NUM_DESKTOPS {
            hwnds.extend(self.desktops.windows_of(d).iter().copied());
        }
        for hwnd in hwnds {
            self.desktops.os_mut().show_window(hwnd, true);
        }
        self.tray.deinit();
    }

    /// Acceso al estado de escritorios (para tests e integracion).
    pub fn desktops(&self) -> &Desktops<O> {
        &self.desktops
    }

    /// Acceso mutable al estado de escritorios.
    pub fn desktops_mut(&mut self) -> &mut Desktops<O> {
        &mut self.desktops
    }

    /// Acceso al icono de bandeja.
    pub fn tray(&self) -> &Tray {
        &self.tray
    }
}

fn default_table_with_ini(cfg: &crate::config::Config) -> Vec<ActionSpec> {
    let mut table = crate::actions::default_table();
    crate::actions::merge_with_ini(&mut table, cfg);
    table
}

/// Crea una ventana de mensajes (sin marco, invisible) para recibir WM_HOTKEY.
pub fn create_message_window(h_instance: HINSTANCE) -> Result<HWND, AppError> {
    let class_name = to_wide("VirgoMsgWnd");
    let window_name = to_wide("Virgo");
    let class = crate::ffi::structs::WNDCLASSW {
        style: 0,
        lpfn_wnd_proc: Some(wnd_proc_trampoline),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance,
        h_icon: 0,
        h_cursor: 0,
        hbr_background: 0,
        lpsz_menu_name: std::ptr::null(),
        lpsz_class_name: class_name.as_ptr(),
    };
    if register_class_w(&class) == 0 {
        return Err(AppError::RegisterClass);
    }

    let h_wnd = create_window_ex_w(
        0,
        &class_name,
        &window_name,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        h_instance,
    );
    if h_wnd == 0 {
        return Err(AppError::CreateWindow);
    }

    Ok(h_wnd)
}

/// Trampolina del WndProc (no usa la app todavia; DefWindowProc es suficiente).
extern "system" fn wnd_proc_trampoline(
    _hwnd: HWND,
    _msg: u32,
    _w_param: usize,
    _l_param: isize,
) -> isize {
    def_window_proc_w(_hwnd, _msg, _w_param, _l_param)
}

/// Registra todos los hotkeys de la tabla; devuelve los ids que fallaron.
/// (E-01: generico sobre el trait Os, nunca mata el proceso).
fn register_table_hotkeys<O: Os>(os: &mut O, table: &[ActionSpec]) -> Vec<ActionId> {
    let mut failed = Vec::new();
    for spec in table {
        if let Some(hk) = spec.hotkey {
            if !os.register_hotkey(spec.id as u32, hk.mods.0 | Mods::NOREPEAT.0, hk.vk) {
                failed.push(spec.id);
            }
        }
    }
    failed
}

/// Busca el ActionId asociado a un id WM_HOTKEY (despacho por tabla, fix B-09/B-10).
fn find_action_id(table: &[ActionSpec], id: u32) -> Option<ActionId> {
    table.iter().find(|s| s.id as u32 == id).map(|s| s.id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    RegisterClass,
    CreateWindow,
    Tray,
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::RegisterClass => write!(f, "no se pudo registrar la clase de ventana"),
            AppError::CreateWindow => write!(f, "no se pudo crear la ventana de mensajes"),
            AppError::Tray => write!(f, "no se pudo crear el icono de bandeja"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<crate::tray::TrayError> for AppError {
    fn from(_error: crate::tray::TrayError) -> Self {
        AppError::Tray
    }
}

/// Numero de escritorios (constante, no configurable).
pub const NUM_DESKTOPS: usize = crate::NUM_DESKTOPS;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_action_id_maps_table() {
        let table = crate::actions::default_table();
        assert_eq!(find_action_id(&table, 1), Some(ActionId::Switch1));
        assert_eq!(find_action_id(&table, 5), Some(ActionId::Switch2));
        assert_eq!(find_action_id(&table, 999), None);
    }
}
