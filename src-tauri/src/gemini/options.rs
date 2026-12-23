use crate::{
    acp,
    agents::event::{Effort, Mode},
    standalone::args::AgentArgs,
    translator::rpc::RpcClient,
};
use serde_json::{Value, json};

pub struct Options {
    pub model: String,
    pub mode: Mode,
    default_model: String,
    effort: Option<Effort>,
    config: Value,
}

fn option<'a>(config: &'a Value, id: &str) -> Option<&'a Value> {
    config["configOptions"]
        .as_array()?
        .iter()
        .find(|v| v["id"] == id)
}

impl Options {
    pub fn start(
        rpc: &RpcClient,
        id: &str,
        args: &AgentArgs,
        config: Value,
    ) -> Result<Self, String> {
        let model = option(&config, "model")
            .and_then(|v| v["currentValue"].as_str())
            .or_else(|| {
                config
                    .pointer("/models/currentModelId")
                    .and_then(Value::as_str)
            })
            .unwrap_or_default()
            .to_owned();
        let mut state = Self {
            default_model: model.clone(),
            model,
            mode: args.mode,
            effort: args.effort,
            config,
        };
        state.set_model(rpc, id, &args.model)?;
        state.set_mode(rpc, id, args.mode)?;
        Ok(state)
    }

    pub fn set_model(&mut self, rpc: &RpcClient, id: &str, requested: &str) -> Result<(), String> {
        let model = if requested.is_empty() {
            &self.default_model
        } else {
            requested
        };
        if !model.is_empty() {
            self.config = acp::call(
                rpc,
                "session/set_config_option",
                json!({"sessionId":id,"configId":"model","value":model}),
            )?;
            self.model = model.to_owned();
        }
        if let Some(effort) = self.effort {
            self.set_effort(rpc, id, effort)?;
        }
        Ok(())
    }

    pub fn set_effort(
        &mut self,
        rpc: &RpcClient,
        id: &str,
        requested: Effort,
    ) -> Result<(), String> {
        let levels = option(&self.config, "thought_level").and_then(|o| o["options"].as_array());
        let rank = match requested {
            Effort::Low => 1,
            Effort::Medium => 2,
            Effort::High => 3,
            Effort::Xhigh | Effort::Max => 4,
        };
        let level = ["low", "medium", "high", "xhigh"][..rank]
            .iter()
            .rev()
            .find(|&&name| levels.is_none_or(|list| list.iter().any(|o| o["value"] == name)))
            .ok_or("Gemini bietet keine passende Denkstufe an")?;
        acp::call(
            rpc,
            "session/set_config_option",
            json!({"sessionId":id,"configId":"thought_level","value":level}),
        )?;
        self.effort = Some(requested);
        Ok(())
    }

    pub fn set_mode(&mut self, rpc: &RpcClient, id: &str, mode: Mode) -> Result<(), String> {
        let value = match mode {
            Mode::Manual => "default",
            Mode::Edit => "accept-edits",
            Mode::Plan => "plan",
            Mode::Auto => "auto",
        };
        acp::call(
            rpc,
            "session/set_mode",
            json!({"sessionId":id,"modeId":value}),
        )?;
        self.mode = mode;
        Ok(())
    }
}
