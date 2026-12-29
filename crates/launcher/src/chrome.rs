//! Makes the window transparent, with the desktop blurred behind it. On Windows 11 the
//! system also rounds its corners.
//!
//! It takes three steps:
//!
//! 1. The window's own GDI surface lies below what we draw, and Windows shows it as solid
//!    white. It cannot be removed, because that needs `WS_EX_NOREDIRECTIONBITMAP` when the
//!    window is created and eframe does not allow it. `clear_redirection_surface` keeps it
//!    transparent instead.
//! 2. We draw to a DirectComposition swapchain with premultiplied alpha
//!    ([`Dx12SwapchainKind::DxgiFromVisual`]). The default DX12 swapchain has no alpha.
//! 3. `SetWindowCompositionAttribute` blurs the desktop behind the window with almost no
//!    tint. How opaque we paint the backdrop decides the tint.
//!
//! [`Dx12SwapchainKind::DxgiFromVisual`]: eframe::wgpu::Dx12SwapchainKind::DxgiFromVisual

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetupCreateNew};
use eframe::wgpu;

/// A wgpu setup that can show a transparent window. Only DX12 supports alpha here. Vulkan
/// and GL stay enabled, so a machine without DX12 gets an opaque launcher instead of none.
pub fn wgpu_options() -> WgpuConfiguration {
    let mut setup = WgpuSetupCreateNew::without_display_handle();
    setup
        .instance_descriptor
        .backend_options
        .dx12
        .presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
    setup.native_adapter_selector = Some(std::sync::Arc::new(pick_adapter));
    WgpuConfiguration {
        wgpu_setup: setup.into(),
        ..Default::default()
    }
}

/// DX12 first, then real GPUs before software rasterisers; always one the window's
/// surface can actually present to.
fn pick_adapter(
    adapters: &[wgpu::Adapter],
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, String> {
    let score = |a: &wgpu::Adapter| {
        let info = a.get_info();
        let backend = match info.backend {
            wgpu::Backend::Dx12 => 0,
            wgpu::Backend::Vulkan => 1,
            _ => 2,
        };
        let device = match info.device_type {
            wgpu::DeviceType::DiscreteGpu | wgpu::DeviceType::IntegratedGpu => 0,
            wgpu::DeviceType::VirtualGpu | wgpu::DeviceType::Other => 1,
            wgpu::DeviceType::Cpu => 2,
        };
        (backend, device)
    };
    adapters
        .iter()
        .filter(|a| surface.is_none_or(|s| a.is_surface_supported(s)))
        .min_by_key(|a| score(a))
        .cloned()
        .inspect(|a| tracing::info!("using adapter {:?}", a.get_info()))
        .ok_or_else(|| "no graphics adapter can present to this window".into())
}

/// What the OS ended up doing for the window, which decides how we paint it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Composition {
    /// Windows rounds the corners of the window itself. The background must then be painted
    /// square, because a second curve would leave a transparent gap.
    pub os_rounds_corners: bool,
    /// The DWM is blurring the desktop behind the window, so the backdrop is painted
    /// translucent and reads as frosted glass.
    pub os_blurs_backdrop: bool,
}

#[cfg(windows)]
pub use windows_impl::apply;

#[cfg(not(windows))]
pub fn apply(_cc: &eframe::CreationContext<'_>) -> Composition {
    Composition::default()
}

#[cfg(windows)]
mod windows_impl {
    use std::sync::atomic::{AtomicIsize, Ordering};

    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        DwmSetWindowAttribute,
    };
    use windows_sys::Win32::Graphics::Gdi::{BLACK_BRUSH, FillRect, GetStockObject, HDC};
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, GWLP_WNDPROC, GetClientRect, SetWindowLongPtrW, WM_ERASEBKGND, WNDPROC,
    };

    use super::Composition;

    /// winit's own window procedure, which ours forwards everything else to.
    static WINIT_WNDPROC: AtomicIsize = AtomicIsize::new(0);

    /// Keeps the window's GDI surface transparent.
    ///
    /// What we draw lies on top of that surface, so it shows through every translucent
    /// pixel. Nobody paints it, and Windows shows an unpainted surface as white. winit
    /// makes Windows respect the surface's alpha, and GDI writes alpha 0, so filling it
    /// with black makes it transparent.
    fn clear_redirection_surface(hwnd: HWND) {
        unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
            unsafe {
                if msg == WM_ERASEBKGND {
                    let mut rc = std::mem::zeroed();
                    GetClientRect(hwnd, &mut rc);
                    FillRect(wp as HDC, &rc, GetStockObject(BLACK_BRUSH));
                    return 1;
                }
                let prev: WNDPROC = std::mem::transmute(WINIT_WNDPROC.load(Ordering::Relaxed));
                CallWindowProcW(prev, hwnd, msg, wp, lp)
            }
        }

        unsafe {
            // Stored before swapping in, so no message can reach `proc` while the
            // previous procedure is still unknown.
            let prev =
                windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
            WINIT_WNDPROC.store(prev, Ordering::Relaxed);
            SetWindowLongPtrW(hwnd, GWLP_WNDPROC, proc as *const () as isize);
        }
    }

    /// Rounded corners and the blurred backdrop. The rounding is Windows 11 only;
    /// the blur works on Windows 10 too. Anything unsupported fails harmlessly and
    /// is reported as not done.
    pub fn apply(cc: &eframe::CreationContext<'_>) -> Composition {
        let Ok(handle) = cc.window_handle() else {
            return Composition::default();
        };
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return Composition::default();
        };
        let hwnd = win.hwnd.get() as HWND;
        clear_redirection_surface(hwnd);

        let set = |attr: i32, value: i32| unsafe {
            DwmSetWindowAttribute(
                hwnd,
                attr as u32,
                (&raw const value).cast(),
                size_of::<i32>() as u32,
            ) >= 0
        };
        // Dark, so the hairline border the DWM draws around a rounded window matches.
        set(DWMWA_USE_IMMERSIVE_DARK_MODE, 1);

        let composition = Composition {
            os_rounds_corners: set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND),
            os_blurs_backdrop: enable_blur(hwnd),
        };
        tracing::info!("window composition: {composition:?}");
        composition
    }

    /// Turns on the acrylic blur with `SetWindowCompositionAttribute(WCA_ACCENT_POLICY)`.
    /// This function is not documented, but has been stable since Windows 10 1803 and other
    /// programs use it too. It is not in the import library, so it is looked up at runtime.
    fn enable_blur(hwnd: HWND) -> bool {
        const WCA_ACCENT_POLICY: u32 = 19;
        const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;

        #[repr(C)]
        struct AccentPolicy {
            state: u32,
            flags: u32,
            /// Tint as 0xAABBGGRR.
            gradient: u32,
            animation: u32,
        }
        #[repr(C)]
        struct Data {
            attribute: u32,
            data: *mut core::ffi::c_void,
            size: usize,
        }
        type SetWindowCompositionAttribute = unsafe extern "system" fn(HWND, *mut Data) -> i32;

        let user32: Vec<u16> = "user32.dll\0".encode_utf16().collect();
        unsafe {
            let module = GetModuleHandleW(user32.as_ptr());
            if module.is_null() {
                return false;
            }
            let Some(f) = GetProcAddress(module, c"SetWindowCompositionAttribute".as_ptr().cast())
            else {
                return false;
            };
            let f: SetWindowCompositionAttribute = std::mem::transmute(f);
            let mut policy = AccentPolicy {
                state: ACCENT_ENABLE_ACRYLICBLURBEHIND,
                flags: 0,
                // Alpha 1, not 0: a fully transparent tint makes acrylic fall back to
                // an opaque fill. One step above zero is invisible but valid.
                gradient: 0x01_00_00_00,
                animation: 0,
            };
            let mut data = Data {
                attribute: WCA_ACCENT_POLICY,
                data: (&raw mut policy).cast(),
                size: size_of::<AccentPolicy>(),
            };
            f(hwnd, &mut data) != 0
        }
    }
}
