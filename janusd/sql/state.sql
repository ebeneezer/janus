-- SPDX-License-Identifier: GPL-3.0-or-later
-- Run once as the owner of a dedicated database. The catalog reader has no role here.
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
GRANT USAGE ON SCHEMA hive TO janusd_state;
GRANT SELECT, INSERT, UPDATE ON hive.preference TO janusd_state;
GRANT SELECT, INSERT, UPDATE, DELETE ON hive.definition,hive.draft TO janusd_state;
COMMIT;
