-- SPDX-License-Identifier: GPL-3.0-or-later
BEGIN;
CREATE OR REPLACE FUNCTION catalog.erase_contents(rid integer) RETURNS void
LANGUAGE plpgsql SET search_path = pg_catalog, janus_browse, catalog, pg_temp AS $$
BEGIN
 DELETE FROM generation_archive ga USING catalog_generation g
  WHERE g.repo_id=rid AND ga.generation_id=g.generation_id;
 DELETE FROM catalog_generation WHERE repo_id=rid;
 IF EXISTS (SELECT FROM origin WHERE repo_id=rid) THEN
  DELETE FROM archive_block b USING archive a JOIN origin o USING(origin_id)
   WHERE o.repo_id=rid AND b.archive_id=a.archive_id;
  DELETE FROM archive a USING origin o WHERE o.repo_id=rid AND a.origin_id=o.origin_id;
  DELETE FROM member m USING item_block i JOIN origin o USING(origin_id)
   WHERE o.repo_id=rid AND m.block_id=i.block_id;
  DELETE FROM item_block i USING origin o WHERE o.repo_id=rid AND i.origin_id=o.origin_id;
  PERFORM catalog.erase_versions(rid);
  DELETE FROM file_path f USING origin o WHERE o.repo_id=rid AND f.origin_id=o.origin_id;
  DELETE FROM origin WHERE repo_id=rid;
 END IF;
 IF EXISTS (SELECT FROM payload WHERE repo_id=rid) THEN
  DELETE FROM extent e USING payload p WHERE p.repo_id=rid AND e.payload_id=p.payload_id;
  DELETE FROM payload WHERE repo_id=rid;
 END IF;
 DELETE FROM chunk WHERE repo_id=rid;
 DELETE FROM repository WHERE repo_id=rid;
END $$;
REVOKE ALL ON FUNCTION catalog.erase_contents(integer) FROM PUBLIC;
COMMIT;
