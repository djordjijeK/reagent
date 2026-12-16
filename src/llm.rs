use std::time::Duration;

use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};

use crate::message::{Message, ModelResponse};

#[derive(Serialize)]
struct LlmRequest<'a> {
    model: &'a str,
    messages: &'a [Message],
    max_tokens: u32,
}

#[derive(Deserialize)]
struct LlmResponse {
    #[serde(rename = "choices")]
    llm_answers: Vec<LlmAnswer>,
}

#[derive(Deserialize)]
struct LlmAnswer {
    #[serde(rename = "message")]
    model_response: ModelResponse,
}

pub struct LlmClient {
    http_client: reqwest::Client,
    base_url: String,
    model: String,
}

impl LlmClient {
    pub fn new(base_url: String, model: String) -> anyhow::Result<Self> {
        let http_client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(600))
            .build()
            .context("cannot create the HTTP client")?;

        Ok(Self {
            http_client,
            base_url,
            model,
        })
    }

    pub async fn request(
        &self,
        messages: &[Message],
        max_tokens: u32,
    ) -> anyhow::Result<ModelResponse> {
        let llm_request = LlmRequest {
            model: &self.model,
            messages,
            max_tokens,
        };

        let http_response = self
            .http_client
            .post(format!("{}/chat/completions", self.base_url))
            .json(&llm_request)
            .send()
            .await
            .context("unable to reach the model server")?;

        let http_status = http_response.status();
        let http_body = http_response
            .text()
            .await
            .context("cannot read the model reply")?;

        ensure!(
            http_status.is_success(),
            "the model server returned {http_status}: {http_body}"
        );

        let llm_answer: LlmResponse = serde_json::from_str(&http_body)
            .with_context(|| format!("unexpected reply: {http_body}"))?;

        let answer = llm_answer
            .llm_answers
            .into_iter()
            .next()
            .context("the reply has no answers")?;

        Ok(answer.model_response)
    }
}
