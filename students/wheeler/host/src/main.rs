use std::io::stdin;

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

    println!();
    let mut quit = false;

    while !quit {
        let mut buffer = String::new();
        println!("What is your name?");

        stdin().read_line(&mut buffer)?;

        let name = buffer.trim();
        let args = json!({"text":name});

        let host = Host::builder(FindTextPrompt::new(PROMPT_NAME, PROMPT)).build();
        let prompt = host.parse(PROMPT_NAME).expect("Could not parse prompt");
        let setup =
            RunSetup::new(MemoryRecorder::new(), OfflineBroker, HostTimer).args(args.to_string());

        let harness = Harness::new(host, prompt, setup);
        let greeting = harness.run().await?.result?;

        println!("\nResponse: {greeting}\n");

        if name.to_lowercase() == "quit" {
            quit = true;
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
