-- create new lios (lines of interest) table
-- lines should be queried for line wide infos e.g. line wide delays
CREATE TABLE lios (
    id CHAR(36) PRIMARY KEY,
    provider VARCHAR(255) NOT NULL,
    line VARCHAR(255) NOT NULL,
    verified BOOLEAN NOT NULL DEFAULT FALSE
)
