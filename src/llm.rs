use std::time::Duration;

use anyhow::{Context, ensure};
use serde::{Deserialize, Serialize};

use crate::config::{ApiKey, Provider};
use crate::message::{Message, ModelResponse};

#[derive(Serialize)]
struct LlmRequest<'a> {
    model: &'a str,
    messages: &'a [Message],
    max_tokens: u32,

    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_effort: Option<&'a str>,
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
    provider: Provider,
    api_key: Option<ApiKey>,
}

impl LlmClient {
    pub fn new(provider: Provider) -> anyhow::Result<Self> {
        let api_key = provider.api_key()?;

        let http_client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(600))
            .build()
            .context("cannot create the HTTP client")?;

        Ok(Self {
            http_client,
            provider,
            api_key,
        })
    }

    pub fn provider(&self) -> &Provider {
        &self.provider
    }

    pub async fn request(
        &self,
        messages: &[Message],
        max_tokens: u32,
    ) -> anyhow::Result<ModelResponse> {
        let llm_request = LlmRequest {
            model: &self.provider.model,
            messages,
            max_tokens,
            reasoning_effort: self.provider.reasoning_effort.as_deref(),
        };

        let mut http_request = self
            .http_client
            .post(format!("{}/chat/completions", self.provider.base_url))
            .json(&llm_request);

        if let Some(api_key) = &self.api_key {
            http_request = http_request.bearer_auth(api_key.get());
        }

        let http_response = http_request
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
