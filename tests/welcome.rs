use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth")
        .where_("mode", "login");
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth")
        .where_("mode", "register");
}

#[laravel::test]
async fn the_welcome_page_renders_for_authenticated_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.acting_as(&user)
        .get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");

    for path in ["/login", "/register"] {
        app.acting_as(&user).get(path).await.assert_redirect_to("/");
    }

    Ok(())
}
