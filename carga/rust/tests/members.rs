use laravel::testing::prelude::*;

#[laravel::test]
async fn a_member_can_be_registered(app: Application) -> laravel::Result<()> {
    app.post("/membros")
        .form([("name", "Maria Exemplo"), ("email", "maria@example.com")])
        .await
        .assert_redirect();

    app.assert_database_has("members", json!({ "email": "maria@example.com" }))
        .await;

    app.get("/membros")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Members/Index")
        .has("members");

    Ok(())
}

#[laravel::test]
async fn an_invalid_email_is_rejected(app: Application) -> laravel::Result<()> {
    app.post("/membros")
        .form([("name", "Maria Exemplo"), ("email", "invalido")])
        .await
        .assert_redirect();

    app.assert_database_count("members", 0).await;

    Ok(())
}
