use laravel::model::update;

use crate::models::User;

/// Stops the tour from opening on its own. The shared demo login is left alone, so every visitor still gets it.
pub async fn complete_tour(user: &mut User) -> laravel::Result<()> {
    if user.is_demo() || user.tour_completed_at.is_some() {
        return Ok(());
    }

    update!(user {
        tour_completed_at: laravel::now().timestamp()
    })
    .await
}
