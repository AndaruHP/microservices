use reqwest::Client;
use serde_json::json;
use std::process::Command;

#[test]
fn test_health_and_crud_operations() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let output = Command::new("cargo")
            .args(["run"])
            .current_dir(".")
            .spawn()
            .expect("Failed to start server");

        tokio::time::sleep(std::time::Duration::from_secs(3)).await;

        let client = Client::new();
        let base_url = "http://localhost:8093";

        let product = client
            .post(format!("{}/products", base_url))
            .json(&json!({
                "name": "Test Product",
                "price": 29.99,
                "stock": 100
            }))
            .send()
            .await
            .expect("Failed to create product");

        assert_eq!(product.status(), 201);

        let body: serde_json::Value = product.json().await.expect("Failed to parse response");
        let id = body["Ok"]["id"].as_str().expect("No ID in response").to_string();

        let get = client
            .get(format!("{}/products/{}", base_url, id))
            .send()
            .await
            .expect("Failed to get product");

        assert_eq!(get.status(), 200);

        let updated = client
            .put(format!("{}/products/{}", base_url, id))
            .json(&json!({
                "name": "Updated Product",
                "price": 39.99
            }))
            .send()
            .await
            .expect("Failed to update product");

        assert_eq!(updated.status(), 200);

        let deleted = client
            .delete(format!("{}/products/{}", base_url, id))
            .send()
            .await
            .expect("Failed to delete product");

        assert_eq!(deleted.status(), 200);
    });
}
