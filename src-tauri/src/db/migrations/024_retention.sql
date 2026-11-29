-- Zeitpunkt (ms seit 1970), zu dem das Scratchpad eines archivierten Vorhabens zuletzt ausgedünnt
-- wurde; NULL = noch nie (ADR 078).
ALTER TABLE projects ADD COLUMN trimmed_at REAL;
