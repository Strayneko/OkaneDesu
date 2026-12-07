use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn user_input_is_escaped_in_the_first_page_load(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let breakout = "</script><script>alert(1)</script>";
    let attribute = "\"><img src=x onerror=alert(1)>";

    for name in [breakout, attribute] {
        app.post("/categories")
            .acting_as(&user)
            .form([("name", name), ("kind", "expense")])
            .await
            .assert_redirect_to("/categories");
    }

    // A plain browser visit renders the props into the HTML shell, where escaping matters.
    app.get("/categories")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("alert(1)")
        .assert_dont_see_html(breakout)
        .assert_dont_see_html("<img src=x");

    Ok(())
}
