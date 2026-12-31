"""Baut den Klickdummy: template.html plus die echte Venice-Modelliste."""

import json
import sys
from datetime import datetime
from pathlib import Path

FAMILIES = (
    ("claude", "Claude"),
    ("openai", "GPT"),
    ("gemini", "Gemini"),
    ("google", "Gemma"),
    ("grok", "Grok"),
    ("deepseek", "DeepSeek"),
    ("qwen", "Qwen"),
    ("zai-org", "GLM"),
    ("z-ai", "GLM"),
    ("glm", "GLM"),
    ("kimi", "Kimi"),
    ("llama", "Llama"),
    ("mistral", "Mistral"),
    ("minimax", "MiniMax"),
)
LEVELS = ("low", "medium", "high", "xhigh", "max")


def family(model_id: str) -> str:
    plain = model_id.removeprefix("e2ee-")
    return next((name for prefix, name in FAMILIES if plain.startswith(prefix)), "Weitere")


def price(pricing: dict, key: str):
    return (pricing.get(key) or {}).get("usd")


def compact(entry: dict) -> dict:
    spec = entry["model_spec"]
    caps = spec.get("capabilities") or {}
    pricing = spec.get("pricing") or {}
    description = " ".join((spec.get("description") or "").split())
    return {
        "id": entry["id"],
        "n": spec.get("name") or entry["id"],
        "f": family(entry["id"]),
        "c": spec.get("availableContextTokens") or entry.get("context_length") or 0,
        "o": spec.get("maxCompletionTokens"),
        "pi": price(pricing, "input"),
        "po": price(pricing, "output"),
        "pc": price(pricing, "cache_input"),
        "v": bool(caps.get("supportsVision")),
        "k": bool(caps.get("optimizedForCode")),
        "e": [level for level in (caps.get("reasoningEffortOptions") or []) if level in LEVELS],
        "ed": caps.get("defaultReasoningEffort"),
        "t": caps.get("supportsFunctionCalling"),
        "u": bool(spec.get("uncensored")) or "uncensored" in entry["id"],
        "p": spec.get("privacy"),
        "b": bool(spec.get("betaModel")),
        "off": bool(spec.get("offline")),
        "cr": entry.get("created") or 0,
        "d": description if len(description) <= 320 else description[:317] + "…",
    }


def main() -> None:
    source, template, target = (Path(arg) for arg in sys.argv[1:4])
    models = [compact(entry) for entry in json.loads(source.read_text(encoding="utf-8"))["data"]]
    stand = datetime.fromtimestamp(source.stat().st_mtime).strftime("%d.%m. %H:%M")
    data = json.dumps(models, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
    page = template.read_text(encoding="utf-8")
    page = page.replace("/*MODELS*/", data).replace("/*STAND*/", json.dumps(stand))
    target.write_text(page, encoding="utf-8")
    print(f"{len(models)} Modelle -> {target} ({target.stat().st_size} Bytes)")


if __name__ == "__main__":
    main()
