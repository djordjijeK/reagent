use anyhow::Context;

use crate::{llm::LlmClient, message::Message};

const MAX_TOKENS: u32 = 4_096;

pub async fn ask(llm_client: &LlmClient, prompt: String) -> anyhow::Result<()> {
    let conversation = [Message::User { content: prompt }];
    let model_response = llm_client.request(&conversation, MAX_TOKENS).await?;

    let answer = model_response
        .content
        .filter(|text| !text.is_empty())
        .context("the model returned an empty answer")?;

    println!("{answer}");

    Ok(())
}

pub async fn doctor(llm_client: &LlmClient) -> anyhow::Result<()> {
    let provider = llm_client.provider();
    let conversation = [Message::User {
        content: "Answer with one word: ok".to_owned(),
    }];

    llm_client.request(&conversation, 16).await?;

    println!(
        "{} answers with the model {}",
        provider.base_url, provider.model
    );

    Ok(())
}
