use serde_json::{Value, json};

#[derive(Default)]
pub struct Tokens {
    pub used: Option<u32>,
    pub size: u32,
}

impl Tokens {
    pub fn update(&mut self, update: &Value) {
        if let (Some(used), Some(size)) = (update["used"].as_u64(), update["size"].as_u64()) {
            self.used = Some(u32::try_from(used).unwrap_or(u32::MAX));
            self.size = u32::try_from(size).unwrap_or(u32::MAX);
        }
    }

    pub fn context(&self, model: &str) -> Result<Value, String> {
        let used = self.used.ok_or("Gemini hat noch keine Token gezählt")?;
        Ok(
            json!({"model":model,"totalTokens":used,"maxTokens":self.size,
            "categories":[{"name":"Verlauf","tokens":used,"kind":"used"}]}),
        )
    }
}
