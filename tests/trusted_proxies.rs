use laravel::testing::prelude::*;

const PROXY: [u8; 4] = [10, 0, 1, 5];
const STRANGER: [u8; 4] = [203, 0, 113, 7];

async fn fail_logins(app: &Application, from: [u8; 4], forwarded_for: &str) {
    for _ in 0..5 {
        app.post("/login")
            .with_ip(from)
            .header("x-forwarded-for", forwarded_for)
            .form([("email", "someone@example.com"), ("password", "wrong")])
            .await;
    }
}

#[laravel::test]
async fn visitors_behind_the_proxy_get_their_own_login_limit(app: Application) {
    fail_logins(&app, PROXY, "198.51.100.1").await;

    app.post("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", "198.51.100.2")
        .form([("email", "someone@example.com"), ("password", "wrong")])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn forwarded_addresses_from_public_callers_are_ignored(app: Application) {
    fail_logins(&app, STRANGER, "198.51.100.1").await;

    app.post("/login")
        .with_ip(STRANGER)
        .header("x-forwarded-for", "198.51.100.2")
        .form([("email", "someone@example.com"), ("password", "wrong")])
        .await
        .assert_too_many_requests();
}
