use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}

#[seeder(without_events)]
pub async fn local_admin() -> laravel::Result<()> {
    if !laravel::config().app.env.is_local() {
        return Err(laravel::Error::msg("The local_admin seeder requires APP_ENV=local."));
    }

    User::first_or_create(
        User::email.eq("admin@example.com"),
        create!(User {
            name: "Admin",
            password: "password",
            ..
        }),
    )
    .await?;

    Ok(())
}
