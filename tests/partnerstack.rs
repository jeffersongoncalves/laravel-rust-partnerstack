use laravel::Application;
use laravel::config::Env;
use laravel::http::client;
use laravel_rust_partnerstack::{
    PartnerStack, PartnerStackConfig, PartnerStackError, PartnerStackServiceProvider,
};
use serde_json::json;

fn ps() -> PartnerStack {
    PartnerStack::new(PartnerStackConfig {
        public_key: "pk".into(),
        secret_key: "sk".into(),
        ..PartnerStackConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn crud_maps_to_verbs_and_paths() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "data": {} }));
            let ps = ps();

            ps.customers().list(json!({ "limit": 5 })).await.unwrap();
            ps.deals()
                .update("d1", json!({ "amount": 10 }))
                .await
                .unwrap();
            ps.deals().delete("d1").await.unwrap();

            let sent: Vec<(String, String)> = http
                .sent()
                .iter()
                .map(|r| (r.method().to_string(), r.url().to_owned()))
                .collect();
            let base = "https://api.partnerstack.com/api/v2";
            assert_eq!(
                sent,
                vec![
                    ("GET".into(), format!("{base}/customers?limit=5")),
                    ("PATCH".into(), format!("{base}/deals/d1")),
                    ("DELETE".into(), format!("{base}/deals/d1")),
                ]
            );
            http.assert_sent(|r| r.header("authorization") == Some("Basic cGs6c2s="));
        })
        .await;
}

#[tokio::test]
async fn errors_carry_the_message() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(422)
                    .json(json!({ "message": "key is taken" })),
            );
            let Err(PartnerStackError::Api { status, message }) =
                ps().partnerships().create(json!({})).await
            else {
                panic!("expected an API error");
            };
            assert_eq!((status, message.as_str()), (422, "key is taken"));
        })
        .await;
}

#[tokio::test]
async fn provider_registers_the_client() {
    let mut env = Env::default();
    env.set(vec![(
        "PARTNERSTACK_BASE_URL".into(),
        "http://ps.test/v2".into(),
    )]);
    let app = Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(PartnerStackServiceProvider);
        })
        .create();
    app.scope(async || {
        let http = client::fake();
        let ps = laravel::container::resolve::<PartnerStack>().await.unwrap();
        ps.groups().list(json!({})).await.unwrap();
        http.assert_sent(|r| r.url() == "http://ps.test/v2/groups");
    })
    .await;
}
