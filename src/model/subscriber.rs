use rocket::{serde::{Deserialize, Serialize, json::to_string}, tokio};
use bambangshop::REQWEST_CLIENT;
use log;

use crate::model::notification::Notification;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Subscriber {
    pub url: String,
    pub name: String,
}

impl Subscriber {
    #[tokio::main]
    pub async fn update(&self, payload: Notification) {
        REQWEST_CLIENT
            .post(&self.url)
            .header("Content-Type", "application/json")
            .body(to_string(&payload).unwrap())
            .send()
            .await
            .ok();
        
        log::warn!(
            "Sent {} notification of: [{}] {}, to: {}",
            payload.status,
            payload.product_type,
            payload.product_title,
            self.url
        );
    }
}