//! Picking a file, and picking a colour from the screen.
use crate::jobs::{Link, Msg};
use smooth_core::color::Color;
use smooth_core::i18n::tr;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicI64, AtomicU8, Ordering::SeqCst};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Blocks, so call it on its own thread.
pub fn file() -> Option<String> {
    // Run on a dedicated STA thread so we never disturb the caller thread's COM apartment.
    let label = tr("Picture");
    std::thread::Builder::new()
        .name("icon dialog".into())
        .spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
                return None;
            }
            let out = (|| {
                let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
                let name = HSTRING::from(label);
                d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(name.as_ptr()), pszSpec: w!("*.png;*.ico;*.jpg;*.jpeg;*.webp;*.bmp") }]).ok()?;
                d.Show(None).ok()?;
                d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok().map(smooth_platform::util::take)
            })();
            CoUninitialize();
            out
        })
        .ok()?
        .join()
        .ok()
        .flatten()
}

pub fn profile(link: &Link, export: Option<smooth_core::profiles::Profile>) {
    use crate::studio::ProfileResult;
    let out = link.clone();
    let polish = smooth_core::i18n::polish();
    if std::thread::Builder::new()
        .name("Studio file picker".into())
        .spawn(move || {
            let result = match profile_dialog(export.is_some(), polish) {
                Ok(Some(path)) => match export {
                    Some(profile) => {
                        if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("tusky-profile")) && smooth_core::store::save(&path, &profile).is_ok() {
                            ProfileResult::Exported
                        } else {
                            ProfileResult::Failed
                        }
                    }
                    None => smooth_core::profiles::Profile::read(&path).map_or(ProfileResult::Failed, |p| ProfileResult::Imported(Box::new(p))),
                },
                Ok(None) => ProfileResult::Cancelled,
                Err(_) => ProfileResult::Failed,
            };
            out.send(Msg::Profile(result));
        })
        .is_err()
    {
        link.send(Msg::Profile(ProfileResult::Failed));
    }
}

fn profile_dialog(save: bool, polish: bool) -> std::io::Result<Option<PathBuf>> {
    // Shell extensions loaded by the file dialog leave caches behind in its process.
    let mut child =
        Command::new(std::env::current_exe()?).args(["--studio-picker", if save { "save" } else { "open" }, if polish { "pl" } else { "en" }]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let parent_lifetime = child.stdin.take();
    let result = child.wait_with_output();
    drop(parent_lifetime);
    let output = result?;
    if !output.status.success() {
        return Err(std::io::Error::other("Studio picker failed"));
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

pub fn run_profile_picker(save: bool, polish: bool) -> std::io::Result<()> {
    smooth_core::i18n::set_polish(polish);
    // EOF ends an abandoned dialog when the owning Tusky exits.
    std::thread::Builder::new().name("Studio picker owner".into()).spawn(|| {
        let _ = std::io::stdin().read(&mut [0]);
        std::process::exit(1);
    })?;
    let path = profile_path(save).map_err(std::io::Error::other)?;
    let mut stdout = std::io::stdout().lock();
    serde_json::to_writer(&mut stdout, &path)?;
    stdout.flush()
}

fn profile_path(save: bool) -> Result<Option<PathBuf>> {
    // SAFETY: the resolver runs on a fresh thread. The STA outlives the dialog and result item.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = (|| {
            let d: IFileDialog = if save {
                CoCreateInstance::<_, IFileSaveDialog>(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?.cast()?
            } else {
                CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?.cast()?
            };
            let label = HSTRING::from(tr("Tusky profile"));
            d.SetFileTypes(&[COMDLG_FILTERSPEC { pszName: PCWSTR(label.as_ptr()), pszSpec: w!("*.tusky-profile") }])?;
            d.SetDefaultExtension(w!("tusky-profile"))?;
            let flags = d.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR;
            d.SetOptions(if save { flags | FOS_OVERWRITEPROMPT } else { flags | FOS_FILEMUSTEXIST })?;
            match d.Show(None) {
                Ok(()) => Ok(Some(smooth_platform::util::take(d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?).into())),
                Err(e) if e.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => Ok(None),
                Err(e) => Err(e),
            }
        })();
        CoUninitialize();
        result
    }
}

/// Where the pointer is while a colour is being picked: x above, y below.
static AT: AtomicI64 = AtomicI64::new(0);
static STATE: AtomicU8 = AtomicU8::new(IDLE);
const IDLE: u8 = 0;
const LOOKING: u8 = 1;
const TAKEN: u8 = 2;
const DROPPED: u8 = 3;

fn under(x: i32, y: i32) -> Color {
    unsafe {
        let dc = GetDC(None);
        if dc.is_invalid() {
            return smooth_core::color::Color::BLACK;
        }
        let c = GetPixel(dc, x, y).0;
        ReleaseDC(None, dc);
        smooth_core::color::rgb((c & 0xff) << 16 | (c & 0xff00) | (c >> 16 & 0xff))
    }
}
fn finish(state: u8) -> LRESULT {
    STATE.store(state, SeqCst);
    unsafe { PostQuitMessage(0) };
    LRESULT(1)
}
// Reading a pixel can take a whole frame, and every movement of the mouse waits for this
// function. So it only writes down where the pointer is.
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && l.0 != 0 && STATE.load(SeqCst) == LOOKING {
            let p = (*(l.0 as *const MSLLHOOKSTRUCT)).pt;
            AT.store((p.x as i64) << 32 | p.y as u32 as i64, SeqCst);
            match w.0 as u32 {
                // Both the press and the release are ours, so nothing under the pointer is clicked.
                WM_LBUTTONDOWN | WM_RBUTTONDOWN => return LRESULT(1),
                WM_LBUTTONUP => return finish(TAKEN),
                WM_RBUTTONUP => return finish(DROPPED),
                _ => {}
            }
        }
        CallNextHookEx(None, code, w, l)
    }
}
unsafe extern "system" fn keys(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 && l.0 != 0 && (*(l.0 as *const KBDLLHOOKSTRUCT)).vkCode == VK_ESCAPE.0 as u32 {
            return finish(DROPPED);
        }
        CallNextHookEx(None, code, w, l)
    }
}

/// Follow the pointer until a click, Esc or the right button.
pub fn colour(link: &Link) {
    if STATE.compare_exchange(IDLE, LOOKING, SeqCst, SeqCst).is_err() {
        return;
    }
    let (x, y) = smooth_platform::util::cursor();
    AT.store((x as i64) << 32 | y as u32 as i64, SeqCst);
    smooth_platform::util::thread("colour hook", || unsafe {
        let hooks = [SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), None, 0), SetWindowsHookExW(WH_KEYBOARD_LL, Some(keys), None, 0)];
        if hooks.iter().all(|h| h.is_ok()) {
            let mut m = MSG::default();
            while GetMessageW(&mut m, None, 0, 0).as_bool() {}
        } else {
            STATE.store(DROPPED, SeqCst);
        }
        for h in hooks.into_iter().flatten() {
            let _ = UnhookWindowsHookEx(h);
        }
    });
    let link = link.clone();
    smooth_platform::util::thread("colour", move || {
        let mut last = None;
        loop {
            let state = STATE.load(SeqCst);
            let at = AT.load(SeqCst);
            let (x, y) = ((at >> 32) as i32, at as i32);
            if state == DROPPED {
                link.send(Msg::Picked(None));
                break;
            }
            // What is under a resting pointer may change as well.
            let now = (under(x, y), x, y, state == TAKEN);
            if last != Some(now) {
                last = Some(now);
                link.send(Msg::Picked(last));
            }
            if state == TAKEN {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
        STATE.store(IDLE, SeqCst);
    });
}
