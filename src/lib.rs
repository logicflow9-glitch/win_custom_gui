use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DispatchMessageW,
    GetMessageW, HCURSOR, HICON, IDC_ARROW, LoadCursorW, MSG, PostQuitMessage, RegisterClassW,
    SW_SHOW, ShowWindow, TranslateMessage, WINDOW_EX_STYLE, WM_DESTROY, WNDCLASSW,
    WS_OVERLAPPEDWINDOW,
};
use windows::core::PCWSTR;

/// Вспомогательная функция для преобразования UTF-8 строк в UTF-16 (широкие строки),
/// которые требуются для Win32 API.
fn to_wide_string(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Обработчик оконных сообщений (Window Procedure).
/// В данной базовой реализации обрабатывается только сообщение о закрытии окна.
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

/// Инициализирует окно и запускает цикл обработки сообщений.
///
/// # Arguments
/// * `title` - Заголовок создаваемого окна.
pub fn run_gui(title: &str) {
    unsafe {
        let class_name = to_wide_string("CustomGuiWindowClass");
        let hinstance = GetModuleHandleW(None).expect("Не удалось получить дескриптор экземпляра");

        // Загрузка стандартного курсора
        let cursor = LoadCursorW(None, IDC_ARROW).expect("Не удалось загрузить курсор");

        let wc = WNDCLASSW {
            hCursor: HCURSOR(cursor.0),
            hIcon: HICON::default(),
            hInstance: hinstance.into(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            ..Default::default()
        };

        RegisterClassW(&wc);

        let title_wide = to_wide_string(title);

        // Создание окна
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title_wide.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            800,
            600,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .expect("Не удалось создать окно");

        // Отображение окна на экране
        let _ = ShowWindow(hwnd, SW_SHOW);

        // Цикл обработки сообщений Windows
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_wide_string() {
        let wide = to_wide_string("Test");
        assert_eq!(
            wide,
            vec![b'T' as u16, b'e' as u16, b's' as u16, b't' as u16, 0]
        );
    }
}
