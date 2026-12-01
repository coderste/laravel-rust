use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registration_creates_an_account_and_starts_a_session(app: Application) {
    let response = app
        .post("/register")
        .from("/register")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "a-long-password"),
            ("password_confirmation", "a-long-password"),
        ])
        .await;

    response.assert_redirect_to("/");
    app.assert_database_has("users", json!({ "name": "Taylor", "email": "taylor@example.com" }))
        .await;
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome");
}

#[laravel::test]
async fn registration_rejects_duplicate_email_and_mismatched_passwords(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("taylor@example.com"))
        .create()
        .await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "a-long-password"),
            ("password_confirmation", "different-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email", "password"]);
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_log_out(app: Application) -> laravel::Result<()> {
    User::factory()
        .state(|user, _| user.email("admin@example").password("password"))
        .create()
        .await?;

    app.post("/login")
        .from("/login")
        .form([("email", "admin@example"), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    let login = app
        .post("/login")
        .from("/login")
        .form([("email", "Admin@Example"), ("password", "password")])
        .await;
    login.assert_redirect_to("/");
    app.get("/").with_cookies_from(&login).await.assert_ok();

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout.assert_redirect_to("/login");
    app.get("/")
        .with_cookies_from(&logout)
        .await
        .assert_redirect_to("/login");
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");

    Ok(())
}
