use platform::testing::TestApp;
use serde_json::json;
use sqlx::PgPool;

const PATH: &str = "/v1/projects";

#[sqlx::test(migrations = "../../migrations")]
async fn a_created_project_can_be_read_and_changed(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let admin = app.admin().await;

    let created = admin.post(PATH, json!({ "name": "  Atrium  " })).await;
    assert_eq!(created.status, 201);
    assert_eq!(created.body["name"], "Atrium");
    assert_eq!(created.body["isArchived"], false);

    let path = format!("{PATH}/{}", created.id());
    assert_eq!(admin.get(&path).await.body, created.body);

    let changed = admin.patch(&path, json!({ "name": "Lobby" })).await;
    assert_eq!(changed.status, 200);
    assert_eq!(changed.body["name"], "Lobby");
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_bad_body_names_the_field(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let admin = app.admin().await;
    for name in ["", "   ", &"x".repeat(121)] {
        let response = admin.post(PATH, json!({ "name": name })).await;
        assert_eq!(response.error(), (400, "invalid_request"), "name: {name:?}");
        assert_eq!(response.bad_fields(), ["/name"]);
    }
    let unknown = admin
        .post(PATH, json!({ "name": "A", "color": "red" }))
        .await;
    assert_eq!(unknown.error(), (400, "invalid_request"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_name_is_used_once_per_tenant(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let (admin, other_tenant) = (app.admin().await, app.admin().await);
    let body = json!({ "name": "Atrium" });
    assert_eq!(admin.post(PATH, body.clone()).await.status, 201);
    assert_eq!(
        admin.post(PATH, body.clone()).await.error(),
        (409, "conflict")
    );
    assert_eq!(other_tenant.post(PATH, body).await.status, 201);
}

#[sqlx::test(migrations = "../../migrations")]
async fn a_name_sent_five_times_at_once_is_used_once(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let admin = app.admin().await;
    let answers = admin
        .post_at_once(PATH, json!({ "name": "Atrium" }), 5)
        .await;
    let created = answers.iter().filter(|answer| answer.status == 201).count();
    let refused = answers
        .iter()
        .filter(|answer| answer.error() == (409, "conflict"))
        .count();
    assert_eq!((created, refused), (1, 4));
}

#[sqlx::test(migrations = "../../migrations")]
async fn an_archived_project_cannot_be_changed(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let admin = app.admin().await;
    let project = admin.post(PATH, json!({ "name": "Atrium" })).await;
    let path = format!("{PATH}/{}", project.id());

    let archived = admin.post(&format!("{path}/archive"), json!({})).await;
    assert_eq!(archived.body["isArchived"], true);
    let change = admin.patch(&path, json!({ "name": "Lobby" })).await;
    assert_eq!(change.error(), (409, "conflict"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn only_an_admin_archives(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let admin = app.admin().await;
    let member = app.member_with(&admin).await;
    let project = admin.post(PATH, json!({ "name": "Atrium" })).await;
    let path = format!("{PATH}/{}/archive", project.id());
    assert_eq!(
        member.post(&path, json!({})).await.error(),
        (403, "permission_denied")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn another_tenant_sees_nothing(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let (admin, other_tenant) = (app.admin().await, app.admin().await);
    let project = admin.post(PATH, json!({ "name": "Atrium" })).await;
    let path = format!("{PATH}/{}", project.id());

    assert_eq!(other_tenant.get(PATH).await.body["data"], json!([]));
    assert_eq!(other_tenant.get(&path).await.error(), (404, "not_found"));
    let change = other_tenant.patch(&path, json!({ "name": "Mine" })).await;
    assert_eq!(change.error(), (404, "not_found"));
    let archive = other_tenant
        .post(&format!("{path}/archive"), json!({}))
        .await;
    assert_eq!(archive.error(), (404, "not_found"));
    assert_eq!(
        app.stranger().get(PATH).await.error(),
        (401, "unauthenticated")
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn the_list_is_newest_first_and_paged(db: PgPool) {
    let app = TestApp::new(db, super::router());
    let admin = app.admin().await;
    for name in ["A", "B", "C"] {
        admin.post(PATH, json!({ "name": name })).await;
    }
    let first = admin.get(&format!("{PATH}?limit=2")).await.body;
    assert_eq!(first["data"][0]["name"], "C");
    assert_eq!(first["data"][1]["name"], "B");

    let cursor = first["nextCursor"].as_str().unwrap();
    let last = admin
        .get(&format!("{PATH}?limit=2&cursor={cursor}"))
        .await
        .body;
    assert_eq!(last["data"][0]["name"], "A");
    assert_eq!(last["nextCursor"], json!(null));
}
