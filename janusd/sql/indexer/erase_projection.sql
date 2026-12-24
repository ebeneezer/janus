-- SPDX-License-Identifier: GPL-3.0-or-later
BEGIN;
CREATE OR REPLACE FUNCTION catalog.erase_projection(rid integer) RETURNS void
LANGUAGE plpgsql SET search_path = pg_catalog, janus_browse, catalog, pg_temp AS $$
BEGIN
 DELETE FROM snapshot WHERE repo_id=rid;
 DELETE FROM published WHERE repo_id=rid;
 DELETE FROM archive_text WHERE repo_id=rid;
 IF NOT EXISTS (SELECT FROM origin WHERE repo_id=rid) THEN RETURN; END IF;
 DELETE FROM tip USING origin o WHERE o.repo_id=rid AND tip.origin_id=o.origin_id;
 DELETE FROM blocks b USING item_block i JOIN origin o USING(origin_id)
  WHERE o.repo_id=rid AND b.block_id=i.block_id;
 DELETE FROM block_files b USING item_block i JOIN origin o USING(origin_id)
  WHERE o.repo_id=rid AND b.block_id=i.block_id;
 DELETE FROM choice c USING file_path f JOIN origin o USING(origin_id)
  WHERE o.repo_id=rid AND c.file_id=f.file_id;
 DELETE FROM occurrences c USING file_path f JOIN origin o USING(origin_id)
  WHERE o.repo_id=rid AND c.file_id=f.file_id;
 DELETE FROM criteria c USING origin o WHERE o.repo_id=rid AND c.origin_id=o.origin_id;
 DELETE FROM facts c USING origin o WHERE o.repo_id=rid AND c.origin_id=o.origin_id;
 DELETE FROM totals c USING origin o WHERE o.repo_id=rid AND c.origin_id=o.origin_id;
 DELETE FROM folders c USING origin o WHERE o.repo_id=rid AND c.origin_id=o.origin_id;
 DELETE FROM path_state c USING origin o WHERE o.repo_id=rid AND c.origin_id=o.origin_id;
END $$;
REVOKE ALL ON FUNCTION catalog.erase_projection(integer) FROM PUBLIC;
COMMIT;
