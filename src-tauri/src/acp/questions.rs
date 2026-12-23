use serde_json::{Map, Value, json};

pub struct Form(Vec<Question>);
struct Question {
    key: String,
    title: String,
    options: Vec<(String, Value)>,
    other: bool,
}

pub fn cancel() -> Value {
    json!({"action":"cancel"})
}

impl Form {
    pub fn parse(params: &Value) -> Option<Self> {
        if params["mode"] != "form" {
            return None;
        }
        let properties = params["requestedSchema"]["properties"].as_object()?;
        let mut questions = Vec::new();
        for (key, schema) in properties {
            if key.ends_with("_other") {
                continue;
            }
            let title = schema["title"]
                .as_str()
                .or_else(|| params["message"].as_str())?;
            let options = schema["oneOf"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| {
                    Some((
                        item["title"].as_str()?.to_owned(),
                        item.get("const")?.clone(),
                    ))
                })
                .collect();
            questions.push(Question {
                key: key.clone(),
                title: title.to_owned(),
                options,
                other: properties.contains_key(&format!("{key}_other")),
            });
        }
        (!questions.is_empty()).then_some(Self(questions))
    }

    pub fn input(&self) -> Value {
        let questions: Vec<_> = self
            .0
            .iter()
            .map(|q| {
                let options: Vec<_> = q
                    .options
                    .iter()
                    .map(|(label, _)| json!({"label":label,"description":""}))
                    .collect();
                json!({"question":q.title,"header":"","options":options,"multiSelect":false})
            })
            .collect();
        json!({"questions":questions})
    }

    pub fn answer(&self, response: &Value) -> Value {
        let Some(given) = response.pointer("/updatedInput/answers") else {
            return cancel();
        };
        let mut content = Map::new();
        for q in &self.0 {
            let Some(answer) = given[&q.title].as_str() else {
                return cancel();
            };
            if let Some((_, value)) = q.options.iter().find(|(label, _)| label == answer) {
                content.insert(q.key.clone(), value.clone());
            } else if q.other {
                content.insert(format!("{}_other", q.key), json!(answer));
            } else if q.options.is_empty() {
                content.insert(q.key.clone(), json!(answer));
            } else {
                return cancel();
            }
        }
        json!({"action":"accept","content":content})
    }
}
