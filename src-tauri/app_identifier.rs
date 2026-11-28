use serde_json::Value;

pub fn resolve_app_identifier(
    base_config: &str,
    tauri_config: Option<&str>,
) -> Result<String, String> {
    let base: Value = serde_json::from_str(base_config)
        .map_err(|error| format!("tauri.conf.json is not JSON: {error}"))?;
    let overlay: Option<Value> = tauri_config
        .map(|json| {
            serde_json::from_str(json).map_err(|error| format!("TAURI_CONFIG is not JSON: {error}"))
        })
        .transpose()?;
    let identifier = match overlay
        .as_ref()
        .and_then(|overlay| overlay.get("identifier"))
    {
        Some(overridden) => overridden,
        None => &base["identifier"],
    };
    identifier
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| "the Tauri config has no string identifier".to_owned())
}
