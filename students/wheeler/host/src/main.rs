use std::io::stdin;

use gateway_client::{
    CompletionOptions, CompletionResult, GatewayClient, GatewayEndpoint, Message, Role,
    SecretString,
};

use runvil::{
    Harness, Host, RunSetup,
    harness::{FindTextPrompt, MemoryRecorder, OfflineBroker, Timer},
};

use serde_json::json;

const PROMPT_NAME: &str = "greet.md";

const PROMPT: &str = r#"---
name: greet
description: Greets the operator by name
runvil: 0
---

## Answer

```lua
return 'Hello, ' .. args.text .. '.'
```
"#;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // println!("Hello, world!");
    //
    // let mut arg_iter = env::args().skip(1);
    //
    // let (Some(prompt_arg), Some(output_arg)) = (arg_iter.next(), arg_iter.next()) else {
    //     eprintln!("usage: host <prompt> <output-dir>");
    //     std::process::exit(2);
    // };
    //
    // let output_path = PathBuf::from(&output_arg);
    //
    // dbg!(&prompt_arg);
    // dbg!(&output_path);

    let host = Host::builder(FindTextPrompt::new(PROMPT_NAME, PROMPT)).build();
    let prompt = host.parse(PROMPT_NAME).expect("Could not parse prompt");

    let mut buffer = String::new();

    println!("\nWhat is your name?");
    stdin().read_line(&mut buffer)?;

    let name = buffer.trim();
    let args = json!({"text":name});
    let setup =
        RunSetup::new(MemoryRecorder::new(), OfflineBroker, HostTimer).args(args.to_string());

    let harness = Harness::new(host, prompt, setup);
    let greeting = harness.run().await?.result?;

    println!("\nResponse: {greeting}\n");

    let client = GatewayClient::new(
        GatewayEndpoint::new("http://127.0.0.1:33749/v1")?,
        SecretString::new("ea6781b644faac93ee600e587f316a6af8a0f0c34986cbe244120514c8b68ef0")?,
    );

    println!();

    loop {
        buffer.clear();

        eprint!("\n> ");
        stdin().read_line(&mut buffer)?;

        let input = buffer.trim();

        if input.to_lowercase() == "\\quit" {
            break;
        }

        let messages = [Message::text(Role::User, input)];

        let completion = client
            .complete(
                &messages,
                None,
                &CompletionOptions::new("anthropic/claude-opus-5-5"),
                |_piece| {},
            )
            .await;

        match completion {
            Ok(completion) => {
                if let CompletionResult::Text(answer) = completion.result() {
                    println!("{answer}");
                }
            }

            Err(e) => {
                eprintln!("{e}");
            }
        }
    }

    Ok(())
}

struct HostTimer;

impl Timer for HostTimer {
    fn sleep(&self, duration: std::time::Duration) -> runvil::BoxFuture<'static, ()> {
        Box::pin(async move { std::thread::sleep(duration) })
    }
}
