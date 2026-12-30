mod layout;

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use wry::WebViewBuilder;

use crate::error::FreeCodeError;

pub fn run() -> Result<(), FreeCodeError> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("FreeCode")
        .with_inner_size(LogicalSize::new(1180.0, 760.0))
        .with_min_inner_size(LogicalSize::new(760.0, 520.0))
        .build(&event_loop)
        .map_err(|error| FreeCodeError::Ui(format!("failed to create window: {error}")))?;

    let webview = WebViewBuilder::new()
        .with_html(layout::DOCUMENT)
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny);

    #[cfg(target_os = "linux")]
    let _webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;

        let container = window.default_vbox().ok_or_else(|| {
            FreeCodeError::Ui("failed to create the native webview container".to_owned())
        })?;
        webview
            .build_gtk(container)
            .map_err(|error| FreeCodeError::Ui(format!("failed to create webview: {error}")))?
    };

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    let _webview = webview
        .build(&window)
        .map_err(|error| FreeCodeError::Ui(format!("failed to create webview: {error}")))?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
    });
}
