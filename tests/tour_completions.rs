use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn a_new_user_is_shown_the_tour_until_they_finish_or_skip_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    assert_eq!(user.tour_completed_at, None);

    app.post("/tour-completions").acting_as(&user).await.assert_no_content();

    assert!(User::find_or_fail(user.id).await?.tour_completed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn finishing_the_tour_again_keeps_the_first_time(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { tour_completed_at: laravel::now().minus(3.days()).timestamp() }).await?;
    let first = User::find_or_fail(user.id).await?.tour_completed_at;

    app.post("/tour-completions").acting_as(&user).await.assert_no_content();

    assert_eq!(User::find_or_fail(user.id).await?.tour_completed_at, first);

    Ok(())
}

#[laravel::test]
async fn the_shared_demo_login_keeps_the_tour_for_every_visitor(app: Application) -> laravel::Result<()> {
    let demo = create!(User::factory() { email: "demo@example.test" }).await?;

    app.post("/tour-completions").acting_as(&demo).await.assert_no_content();

    assert_eq!(User::find_or_fail(demo.id).await?.tour_completed_at, None);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_complete_the_tour(app: Application) {
    app.post("/tour-completions").await.assert_redirect_to("/login");
}
