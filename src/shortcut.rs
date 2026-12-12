use std::path::PathBuf;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows_core::{Interface, HSTRING, PCWSTR};

pub fn ensure_start_menu_shortcut() {
    let Ok(exe_path) = std::env::current_exe() else {
        return;
    };
    let Some(appdata) = std::env::var_os("APPDATA") else {
        return;
    };

    let programs_dir = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs");
    let _ = std::fs::create_dir_all(&programs_dir);

    let shortcut_path = programs_dir.join("Chess.lnk");
    let target_str = exe_path.to_string_lossy().into_owned();
    let work_dir = exe_path
        .parent()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    unsafe {
        let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let initialized = hr.is_ok();

        if let Ok(link) = CoCreateInstance::<_, IShellLinkW>(&ShellLink, None, CLSCTX_INPROC_SERVER)
        {
            let target_w = HSTRING::from(&target_str);
            let dir_w = HSTRING::from(&work_dir);
            let desc_w = HSTRING::from("Chess.com Desktop Client");
            let lnk_w = HSTRING::from(shortcut_path.to_string_lossy().as_ref());

            let _ = link.SetPath(PCWSTR(target_w.as_ptr()));
            let _ = link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()));
            let _ = link.SetIconLocation(PCWSTR(target_w.as_ptr()), 0);
            let _ = link.SetDescription(PCWSTR(desc_w.as_ptr()));

            if let Ok(file) = link.cast::<IPersistFile>() {
                let _ = file.Save(PCWSTR(lnk_w.as_ptr()), true);
            }
        }

        if initialized {
            CoUninitialize();
        }
    }
}
