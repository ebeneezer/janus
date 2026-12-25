-- SPDX-License-Identifier: GPL-3.0-or-later
-- The server login owns its dedicated state database.
BEGIN;
CREATE SCHEMA hive;
REVOKE ALL ON SCHEMA public FROM PUBLIC;
CREATE TABLE hive.preference (
 device text PRIMARY KEY,
 revision bigint NOT NULL CHECK (revision > 0),
 issuer text NOT NULL,
 layout jsonb NOT NULL CHECK (jsonb_typeof(layout)='object')
);
CREATE TABLE hive.definition (
 server text NOT NULL,
 device text NOT NULL,
 id text NOT NULL,
 header jsonb NOT NULL,
 body jsonb NOT NULL,
 PRIMARY KEY (server,device,id)
);
CREATE TABLE hive.draft (
 server text NOT NULL,
 device text NOT NULL,
 body jsonb NOT NULL,
 PRIMARY KEY (server,device)
);
REVOKE ALL ON SCHEMA hive FROM PUBLIC;
-- Existing state databases can apply just the following table.
CREATE TABLE IF NOT EXISTS hive.maintenance (
 server text NOT NULL,
 job text NOT NULL CHECK (job IN ('compact','prune')),
 span bigint NOT NULL,
 due bigint NOT NULL,
 claimed boolean NOT NULL DEFAULT false,
 report jsonb,
 PRIMARY KEY (server,job)
);
COMMIT;
