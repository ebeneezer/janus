-- SPDX-License-Identifier: GPL-3.0-or-later
-- The only callable entry point. Run after erase_versions, erase_projection and erase_contents.
BEGIN;
CREATE OR REPLACE FUNCTION catalog.erase_managed(label text, pin bytea) RETURNS void
LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, janus_browse, catalog, pg_temp AS $$
DECLARE rid integer;
BEGIN
 IF label IS NULL OR label !~ '^[A-Za-z0-9][A-Za-z0-9_.-]{0,63}$'
    OR pin IS NULL OR octet_length(pin)<>32 THEN
  RAISE EXCEPTION 'invalid repository identity';
 END IF;
 IF NOT pg_try_advisory_xact_lock(656908733) THEN
  RAISE EXCEPTION 'catalog busy' USING ERRCODE='55P03';
 END IF;
 SELECT repo_id INTO rid FROM repository WHERE name=label AND borg_id=pin FOR UPDATE;
 IF EXISTS(SELECT FROM repository WHERE (name=label OR borg_id=pin) AND repo_id IS DISTINCT FROM rid)
    OR EXISTS(SELECT FROM snapshot WHERE (name=label OR borg_id=pin OR repo_id=rid)
     AND (repo_id IS DISTINCT FROM rid OR name IS DISTINCT FROM label OR borg_id IS DISTINCT FROM pin)) THEN
  RAISE EXCEPTION 'repository identity changed';
 END IF;
 -- A newly created repository may have no index yet.
 IF rid IS NOT NULL THEN
  PERFORM catalog.erase_projection(rid);
  PERFORM catalog.erase_contents(rid);
 END IF;
END $$;
REVOKE ALL ON FUNCTION catalog.erase_managed(text,bytea) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION catalog.erase_managed(text,bytea) TO janusd_indexer;
COMMIT;
