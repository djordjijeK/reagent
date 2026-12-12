use anyhow::Context;

use serde_json::json;

fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().context("cannot load .env (copy .env.example to .env)")?;

    let base_url = std::env::var("OPENAI_BASE_URL").context("OPENAI_BASE_URL must be set")?;
    let model = std::env::var("OPENAI_MODEL").context("OPENAI_MODEL must be set")?;
    let api_key = std::env::var("OPENAI_API_KEY").context("OPENAI_API_KEY must be set")?;

    let prompt = std::env::args()
        .nth(1)
        .context("usage: cargo run -- \"<prompt>\"")?;

    let body = json!({"model": model, "messages": [{"role": "user", "content": prompt}], "max_tokens": 1024, "reasoning_effort": "low"});

    let client = reqwest::blocking::Client::new();
    let response = client
        .post(format!("{base_url}/chat/completions"))
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .context("cannot reach the model server")?;

    let status = response.status();
    let text = response.text().context("cannot read response body")?;
    if !status.is_success() {
        anyhow::bail!("model server returned {status}: {text}");
    }

    let data: serde_json::Value =
        serde_json::from_str(&text).context("response is not valid JSON")?;

    let content = data["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("(no content)");

    println!("{content}");

    let prompt_tokens = data["usage"]["prompt_tokens"].as_u64().unwrap_or(0);
    let completion_tokens = data["usage"]["completion_tokens"].as_u64().unwrap_or(0);

    println!("{prompt_tokens} / {completion_tokens}");

    Ok(())
}

// Step s0.4 (read it): a sample response, with the fields we need.
// {
//   "choices": [ { "message": { "role": "assistant",
//                               "content": "Hello!",          <- the reply (can be missing)
//                               "reasoning": "..." } } ],     <- the thinking (ignore it)
//   "usage": { "prompt_tokens": 12, "completion_tokens": 85 } <- token counts
// }
