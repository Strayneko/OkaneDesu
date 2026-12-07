use laravel::http::client;
use serde_json::json;

use crate::config::services::Discord;

pub struct ErrorReport {
    pub source: &'static str,
    pub message: String,
    pub path: Option<String>,
    pub user_agent: Option<String>,
    pub stack: Option<String>,
}

/// Posts the error to the Discord webhook, doing nothing when no webhook is configured.
pub async fn send_error_report(report: ErrorReport) -> laravel::Result<()> {
    let Some(webhook) = laravel::config()
        .section::<Discord>()
        .webhook_url
        .clone()
        .filter(|url| !url.is_empty())
    else {
        return Ok(());
    };

    let now = laravel::now().timestamp();
    let agent = report.user_agent.as_deref().unwrap_or_default();
    let stack = report.stack.as_deref().unwrap_or("No stack trace");
    let path = report.path.as_deref().map(without_secrets);
    let embed = json!({
        "title": truncate(&format!("{} error: {}", report.source, report.message), 256),
        "description": format!("```\n{}\n```", truncate(stack, 3900)),
        "color": 0xd14343,
        "fields": [
            { "name": "Path", "value": field(path), "inline": false },
            { "name": "Time", "value": format!("<t:{}:F>", now.as_second()), "inline": false },
            { "name": "Browser", "value": browser(agent), "inline": true },
            { "name": "OS", "value": os(agent), "inline": true },
            { "name": "User agent", "value": field(report.user_agent.as_deref()), "inline": false },
            { "name": "Environment", "value": laravel::config().app.env.to_string(), "inline": true },
        ],
        "timestamp": now.to_string(),
    });

    client::post(webhook)
        .json(json!({ "embeds": [embed] }))
        .ensure_successful()
        .await?;

    Ok(())
}

fn field(value: Option<&str>) -> String {
    truncate(value.filter(|value| !value.is_empty()).unwrap_or("Unknown"), 1024)
}

/// Query strings and these links carry reset tokens, emails or OAuth codes, which must not reach the chat log.
fn without_secrets(path: &str) -> &str {
    let path = path.split('?').next().unwrap_or_default();
    ["/reset-password/", "/password-changes/", "/verify-email/"]
        .into_iter()
        .find(|prefix| path.starts_with(prefix))
        .unwrap_or(path)
}

fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

// Order matters: Edge and Opera also say "Chrome", and Chrome also says "Safari"...
fn browser(agent: &str) -> &'static str {
    [
        ("Edg/", "Edge"),
        ("OPR/", "Opera"),
        ("SamsungBrowser/", "Samsung Internet"),
        ("Firefox/", "Firefox"),
        ("FxiOS/", "Firefox"),
        ("CriOS/", "Chrome"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ]
    .into_iter()
    .find(|(token, _)| agent.contains(token))
    .map_or("Unknown", |(_, name)| name)
}

fn os(agent: &str) -> &'static str {
    [
        ("Windows", "Windows"),
        ("Android", "Android"),
        ("iPhone", "iOS"),
        ("iPad", "iPadOS"),
        ("Mac OS X", "macOS"),
        ("CrOS", "ChromeOS"),
        ("Linux", "Linux"),
    ]
    .into_iter()
    .find(|(token, _)| agent.contains(token))
    .map_or("Unknown", |(_, name)| name)
}
