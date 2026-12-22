use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_greets(app: Application) {
    app.get("/api/v0/greeting").await.assert_ok().assert_see("Hello World");
}

#[laravel::test]
async fn the_api_returns_a_users_name(app: Application) {
    let user = User::factory().create().await.unwrap();

    app.get(format!("/api/v0/name/{}", user.id))
        .await
        .assert_ok()
        .assert_see(&user.name);
}

#[laravel::test]
async fn an_unknown_user_is_not_found(app: Application) {
    app.get("/api/v0/name/999").await.assert_status(404);
}
