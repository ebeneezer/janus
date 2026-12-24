-- SPDX-License-Identifier: GPL-3.0-or-later
BEGIN;
CREATE OR REPLACE FUNCTION catalog.erase_versions(rid integer) RETURNS void
LANGUAGE plpgsql SET search_path = pg_catalog, janus_browse, catalog, pg_temp AS $$
BEGIN
 -- Keep attributes shared with other repositories.
 CREATE TEMP TABLE erased_attributes ON COMMIT DROP AS
  SELECT DISTINCT v.attr_id FROM file_version v JOIN file_path f USING(file_id)
   JOIN origin o USING(origin_id) WHERE o.repo_id=rid;
 DELETE FROM file_version v USING file_path f JOIN origin o USING(origin_id)
  WHERE o.repo_id=rid AND f.file_id=v.file_id;
 DELETE FROM pg_temp.erased_attributes a USING file_version v WHERE a.attr_id=v.attr_id;
 DELETE FROM attr_text t USING pg_temp.erased_attributes a WHERE t.attr_id=a.attr_id;
 DELETE FROM xattr x USING pg_temp.erased_attributes a WHERE x.attr_id=a.attr_id;
 DELETE FROM attributes t USING pg_temp.erased_attributes a WHERE t.attr_id=a.attr_id;
 DROP TABLE pg_temp.erased_attributes;
END $$;
REVOKE ALL ON FUNCTION catalog.erase_versions(integer) FROM PUBLIC;
COMMIT;
