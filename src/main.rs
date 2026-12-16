use reagent::llm::LlmClient;
use reagent::message::{Message, ModelResponse};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let reply = r#"{
        "role": "assistant",
        "content": null,
        "tool_calls": [{
            "id": "call_0",
            "type": "function",
            "function": { "name": "execute", "arguments": "{\"command\":\"ls\"}" }
        }]
    }"#;

    let action: ModelResponse = serde_json::from_str(reply)?;

    let conversation = [
        Message::System {
            content: "You work in a container.".to_owned(),
        },
        Message::User {
            content: "List the files.".to_owned(),
        },
        Message::Assistant(action),
        Message::Tool {
            tool_call_id: "call_0".to_owned(),
            content: "a.txt".to_owned(),
        },
        Message::User {
            content: "What is the capital of Netherlands?".to_owned(),
        },
    ];

    let llm_client = LlmClient::new(
        "http://localhost:11434/v1".to_owned(),
        "qwen3.5:9b".to_owned(),
    )?;

    let model_response: ModelResponse = llm_client.request(&conversation, 4096).await?;
    println!("{model_response:#?}");

    Ok(())
}
