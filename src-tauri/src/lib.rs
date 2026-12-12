use tauri::{LogicalPosition, LogicalSize, Manager, WebviewBuilder, WebviewUrl};

#[tauri::command]
fn navigate(app: tauri::AppHandle, url: String) -> Result<String, String> {
    let target = if url.starts_with("http://") || url.starts_with("https://") {
        url
    } else if url.contains('.') && !url.contains(' ') {
        format!("https://{}", url)
    } else {
        format!("https://duckduckgo.com/?q={}", url.replace(' ', "+"))
    };

    let parsed_url: tauri::Url = target.parse().map_err(|e| format!("URL invalide: {}", e))?;

    if let Some(webview) = app.get_webview("lys-tab-1") {
        webview
            .navigate(parsed_url)
            .map_err(|e| format!("Erreur de navigation: {}", e))?;
    }

    Ok(target)
}

#[tauri::command]
fn nav_action(app: tauri::AppHandle, action: String) {
    if let Some(webview) = app.get_webview("lys-tab-1") {
        let js = match action.as_str() {
            "back" => "window.history.back()",
            "forward" => "window.history.forward()",
            "reload" => "window.location.reload()",
            "home" => "window.location.href = 'https://cira.ca'",
            _ => "",
        };
        if !js.is_empty() {
            let _ = webview.eval(js);
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_window("main").unwrap();
            let size = window.inner_size().unwrap();
            let scale = window.scale_factor().unwrap();
            let width = size.width as f64 / scale;
            let height = size.height as f64 / scale;

            let toolbar_height = 52.0;

            let webview_builder = WebviewBuilder::new(
                "lys-tab-1",
                WebviewUrl::External("https://cira.ca".parse().unwrap()),
            );

            let webview = window
                .add_child(
                    webview_builder,
                    LogicalPosition::new(0.0, toolbar_height),
                    LogicalSize::new(width, height - toolbar_height),
                )
                .unwrap();

            let w_clone = webview.clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::Resized(new_size) = event {
                    let w = new_size.width as f64 / scale;
                    let h = new_size.height as f64 / scale;
                    let _ = w_clone.set_position(LogicalPosition::new(0.0, toolbar_height));
                    let _ = w_clone.set_size(LogicalSize::new(w, (h - toolbar_height).max(0.0)));
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![navigate, nav_action])
        .run(tauri::generate_context!())
        .expect("Erreur au démarrage de Lys");
}
