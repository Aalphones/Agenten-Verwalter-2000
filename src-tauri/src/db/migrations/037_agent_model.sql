-- Aus dem Codex-Modell wird das Modell der Übersetzer-Betriebsart (ADR 103). Es gilt nur für die
-- Betriebsart derselben Zeile; in jeder anderen hat die Kennung keine Bedeutung.
ALTER TABLE sessions RENAME COLUMN codex_model TO agent_model;
UPDATE sessions SET agent_model = NULL WHERE operating_mode <> 'codex';

-- Eine Station ohne eigene Betriebsart erbt sie beim Start; ihr Modell bleibt deshalb stehen.
ALTER TABLE implementation_stations RENAME COLUMN codex_model TO agent_model;
UPDATE implementation_stations SET agent_model = NULL
WHERE operating_mode IS NOT NULL AND operating_mode <> 'codex';

UPDATE settings SET key = 'default_agent_model' WHERE key = 'default_codex_model';
