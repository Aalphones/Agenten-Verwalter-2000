ALTER TABLE implementations ADD COLUMN vars TEXT NOT NULL DEFAULT '{}';
ALTER TABLE implementation_phases ADD COLUMN vars TEXT NOT NULL DEFAULT '{}';
