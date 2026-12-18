use reagent::{
    config::Provider,
    llm::LlmClient,
    message::{FunctionCall, Message, ModelResponse, ToolCall},
};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

#[tokio::test]
async fn when_messages_of_every_role_are_sent_then_request_body_is_valid_chat_completions_json() {
    let mocked_server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{"message": {"role": "assistant", "content": "In the current directory there is one file: file.txt."}}]
        })))
        .mount(&mocked_server)
        .await;

    let conversation = [
        Message::System {
            content: "You are helpful assistant! Answer user questions correctly!".to_owned(),
        },
        Message::User {
            content: "List the files in the current directory!".to_owned(),
        },
        Message::Assistant(ModelResponse {
            content: None,
            tool_calls: vec![ToolCall {
                id: "call_0".to_owned(),
                kind: "function".to_owned(),
                function: FunctionCall {
                    name: "execute".to_owned(),
                    arguments: r#"{"command":"ls"}"#.to_owned(),
                },
            }],
        }),
        Message::Tool {
            tool_call_id: "call_0".to_owned(),
            content: "file.txt".to_owned(),
        },
        Message::Assistant(ModelResponse {
            content: Some("There is one file: file.txt.".to_owned()),
            tool_calls: vec![],
        }),
    ];

    let provider = Provider {
        base_url: mocked_server.uri(),
        model: "llm-model".to_owned(),
        reasoning_effort: Some("low".to_owned()),
        api_key_env: None,
    };

    let llm_client = LlmClient::new(provider).unwrap();

    let model_response = llm_client.request(&conversation, 256).await.unwrap();

    assert_eq!(
        model_response.content.as_deref(),
        Some("In the current directory there is one file: file.txt.")
    );

    let requests = mocked_server.received_requests().await.unwrap();
    let body: Value = requests[0].body_json().unwrap();

    assert_eq!(
        body,
        json!({
            "model": "llm-model",
            "reasoning_effort": "low",
            "max_tokens": 256,
            "messages": [
                { "role": "system", "content": "You are helpful assistant! Answer user questions correctly!" },
                { "role": "user", "content": "List the files in the current directory!" },
                {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_0",
                        "type": "function",
                        "function": { "name": "execute", "arguments": "{\"command\":\"ls\"}" }
                    }]
                },
                { "role": "tool", "tool_call_id": "call_0", "content": "file.txt" },
                { "role": "assistant", "content": "There is one file: file.txt." }
            ]
        })
    );
}
