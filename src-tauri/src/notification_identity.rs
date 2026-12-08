//! Windows notification identity.
//!
//! Windows toast notifications for unpackaged desktop apps need an
//! AppUserModelID and a Start-menu shortcut carrying the same ID. The Tauri
//! NSIS installer creates that shortcut for installed copies; portable copies
//! get one here on first launch. The process AUMID is set for every launch so
//! notifications work even when the executable is started directly.

use std::path::PathBuf;

use tauri::AppHandle;

/// Registers the process identity and, for portable copies, a Start-menu
/// shortcut so Windows can display toasts for Orbit.
pub fn prepare(app: &AppHandle) {
    #[cfg(windows)]
    windows_impl::prepare(app);

    #[cfg(not(windows))]
    let _ = app;
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        IPersistFile,
    };
    use windows::Win32::System::Variant::VT_LPWSTR;
    use windows::Win32::UI::Shell::{
        IShellLinkW, PropertiesSystem::IPropertyStore, SetCurrentProcessExplicitAppUserModelID,
        ShellLink,
    };
    use windows::core::{HSTRING, Interface, PWSTR};

    /// `PKEY_AppUserModel_ID` from the Windows property system.
    const PKEY_APP_USER_MODEL_ID: PROPERTYKEY = PROPERTYKEY {
        fmtid: windows::core::GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
        pid: 5,
    };

    #[allow(unsafe_code)]
    pub fn prepare(app: &AppHandle) {
        let aumid = app.config().identifier.clone();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if let Err(error) =
                SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(aumid.as_str()))
            {
                log::warn!("failed to register the Windows AppUserModelID: {error}");
            }
        }
        if let Err(error) = ensure_start_menu_shortcut(&aumid) {
            log::warn!("failed to prepare the Windows notification shortcut: {error}");
        }
    }

    #[allow(unsafe_code)]
    fn ensure_start_menu_shortcut(aumid: &str) -> Result<(), String> {
        if has_start_menu_shortcut() {
            return Ok(());
        }
        let target = std::env::current_exe().map_err(|error| error.to_string())?;
        let target_text = target.to_string_lossy().into_owned();
        let working_dir = target
            .parent()
            .map(|directory| directory.to_string_lossy().into_owned())
            .unwrap_or_default();
        let path = start_menu_programs()
            .ok_or_else(|| "the Start-menu folder is unavailable".to_string())?
            .join("Orbit.lnk");
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }

        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                .map_err(|error| error.to_string())?;
            link.SetPath(&HSTRING::from(target_text.as_str()))
                .map_err(|error| error.to_string())?;
            link.SetWorkingDirectory(&HSTRING::from(working_dir.as_str()))
                .map_err(|error| error.to_string())?;
            link.SetIconLocation(&HSTRING::from(target_text.as_str()), 0)
                .map_err(|error| error.to_string())?;

            let store: IPropertyStore = link.cast().map_err(|error| error.to_string())?;
            let mut wide: Vec<u16> = aumid.encode_utf16().collect();
            wide.push(0);
            let mut value = PROPVARIANT::default();
            let variant = &mut *value.Anonymous.Anonymous;
            variant.vt = VT_LPWSTR;
            variant.Anonymous.pwszVal = PWSTR(wide.as_mut_ptr());
            store
                .SetValue(&PKEY_APP_USER_MODEL_ID, &value)
                .map_err(|error| error.to_string())?;
            store.Commit().map_err(|error| error.to_string())?;

            let file: IPersistFile = link.cast().map_err(|error| error.to_string())?;
            file.Save(&HSTRING::from(path.to_string_lossy().as_ref()), true)
                .map_err(|error| error.to_string())?;
        }
        log::info!(
            "created the Windows notification shortcut at {}",
            path.display()
        );
        Ok(())
    }

    fn start_menu_programs() -> Option<PathBuf> {
        std::env::var_os("APPDATA").map(|root| {
            PathBuf::from(root)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
        })
    }

    fn has_start_menu_shortcut() -> bool {
        let mut roots = Vec::new();
        if let Some(root) = start_menu_programs() {
            roots.push(root);
        }
        if let Some(program_data) = std::env::var_os("ProgramData") {
            roots.push(
                PathBuf::from(program_data)
                    .join("Microsoft")
                    .join("Windows")
                    .join("Start Menu")
                    .join("Programs"),
            );
        }
        roots.iter().any(|root| contains_orbit_shortcut(root, 0))
    }

    fn contains_orbit_shortcut(directory: &std::path::Path, depth: usize) -> bool {
        if depth > 3 {
            return false;
        }
        let Ok(entries) = std::fs::read_dir(directory) else {
            return false;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("Orbit.lnk"))
            {
                return true;
            }
            if path.is_dir() && contains_orbit_shortcut(&path, depth + 1) {
                return true;
            }
        }
        false
    }
}
