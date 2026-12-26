//! Keyboard layouts of the window in front, and how to ask that window to change one.
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Globalization::{GetLocaleInfoW, LOCALE_SABBREVLANGNAME, LOCALE_SNATIVELANGUAGENAME};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutList, HKL};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, PostMessageW, WM_INPUTLANGCHANGEREQUEST};

/// One installed layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The `HKL`, as Windows hands it over.
    pub id: isize,
    pub lang: u16,
    /// Short mark: `ENG`, `RUS`.
    pub tag: String,
    /// The language's own name: `English`, `русский`.
    pub name: String,
}

fn text(lang: u16, kind: u32) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetLocaleInfoW(lang as u32, kind, Some(&mut buf)) };
    if n <= 1 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..n as usize - 1])
}

fn describe(hkl: HKL) -> Layout {
    let lang = (hkl.0 as usize & 0xffff) as u16;
    let tag = text(lang, LOCALE_SABBREVLANGNAME).to_uppercase();
    let mut name = text(lang, LOCALE_SNATIVELANGUAGENAME);
    if let Some(first) = name.chars().next() {
        name = first.to_uppercase().collect::<String>() + &name[first.len_utf8()..];
    }
    Layout { id: hkl.0 as isize, lang, tag: if tag.is_empty() { format!("{lang:04X}") } else { tag }, name }
}

/// Layouts Windows will switch between.
pub fn layouts() -> Vec<Layout> {
    let n = unsafe { GetKeyboardLayoutList(None) };
    if n <= 0 {
        return vec![];
    }
    let mut buf = vec![HKL::default(); n as usize];
    let n = unsafe { GetKeyboardLayoutList(Some(&mut buf)) }.max(0) as usize;
    buf.truncate(n);
    let mut out = Vec::new();
    for hkl in buf {
        let one = describe(hkl);
        if !out.iter().any(|x: &Layout| x.id == one.id) {
            out.push(one);
        }
    }
    out
}

/// The layout of the window that has the keyboard.
pub fn current() -> Option<Layout> {
    unsafe {
        let hwnd = GetForegroundWindow();
        let thread = if hwnd.0.is_null() { 0 } else { GetWindowThreadProcessId(hwnd, None) };
        let hkl = GetKeyboardLayout(thread);
        (!hkl.0.is_null()).then(|| describe(hkl))
    }
}

/// Ask the window in front to use this layout. The bar itself does not take the keyboard.
pub fn choose(id: isize) {
    unsafe {
        let hwnd = GetForegroundWindow();
        if !hwnd.0.is_null() {
            let _ = PostMessageW(Some(hwnd), WM_INPUTLANGCHANGEREQUEST, WPARAM(0), LPARAM(id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_current_layout_is_one_of_the_installed_ones() {
        let list = layouts();
        assert!(!list.is_empty());
        let Some(now) = current() else { return };
        assert!(list.iter().any(|l| l.id == now.id || l.lang == now.lang), "{now:?} not in {list:?}");
        assert!(!now.tag.is_empty());
    }
}
