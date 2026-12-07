use app::models::User;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

const CHROME_ON_WINDOWS: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

fn app_with_webhook() -> Application {
    app::testing::configure()
        .with_env("DISCORD_WEBHOOK_URL", "https://discord.test/webhook")
        .create()
}

fn browser_error() -> serde_json::Value {
    json!({ "message": "x is undefined", "stack": "at render (app.js:1:2)", "path": "/budgets?month=12" })
}

#[laravel::test(app = app_with_webhook)]
async fn browser_errors_are_sent_to_discord(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;

    app.post("/client-errors")
        .acting_as(&user)
        .header("user-agent", CHROME_ON_WINDOWS)
        .json(browser_error())
        .await
        .assert_no_content();

    http.assert_sent(|request| {
        let embed = request.data()["embeds"][0].to_string();
        request.url() == "https://discord.test/webhook"
            && [
                "Browser error: x is undefined",
                "\"/budgets\"",
                "\"Chrome\"",
                "\"Windows\"",
                "<t:",
            ]
            .iter()
            .all(|detail| embed.contains(detail))
    });

    Ok(())
}

#[laravel::test(app = app_with_webhook)]
async fn secret_links_are_left_out_of_reports(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;

    app.post("/client-errors")
        .acting_as(&user)
        .json(json!({ "message": "boom", "path": "/reset-password/s3cret-token?email=a@b.test" }))
        .await
        .assert_no_content();

    http.assert_sent(|request| {
        let embed = request.data()["embeds"][0].to_string();
        embed.contains("/reset-password/") && !embed.contains("s3cret-token") && !embed.contains("a@b.test")
    });

    Ok(())
}

#[laravel::test(app = app_with_webhook)]
async fn guests_cannot_send_reports(app: Application) {
    let http = client::fake();

    app.post("/client-errors")
        .json(browser_error())
        .await
        .assert_unauthorized();

    http.assert_nothing_sent();
}

#[laravel::test]
async fn nothing_is_sent_without_a_webhook(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;

    app.post("/client-errors")
        .acting_as(&user)
        .json(browser_error())
        .await
        .assert_no_content();

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn client_errors_need_a_message_and_path(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/client-errors")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_invalid(&["message", "path"]);

    Ok(())
}
