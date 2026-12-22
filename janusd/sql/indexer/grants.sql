-- SPDX-License-Identifier: GPL-3.0-or-later
-- Run after installing the catalog and browse projection. Provision login separately.
GRANT USAGE ON SCHEMA catalog, janus_browse TO janusd_indexer;
SET search_path = catalog, pg_catalog;
GRANT SELECT, INSERT ON repository, origin, archive, item_block, archive_block, member,
 file_path, file_version, attributes, xattr, payload, chunk, extent, catalog_generation,
 generation_archive TO janusd_indexer;
GRANT SELECT ON current_archive TO janusd_indexer;
GRANT UPDATE (manifest_id) ON repository, catalog_generation TO janusd_indexer;
GRANT UPDATE (hostname) ON origin TO janusd_indexer;
GRANT USAGE ON SEQUENCE catalog_generation_generation_id_seq TO janusd_indexer;
SET search_path = janus_browse, pg_catalog;
GRANT SELECT, INSERT, DELETE ON snapshot, published, blocks, tip, path_state, folders, choice, totals,
 facts, archive_text, criteria, block_files TO janusd_indexer;
GRANT SELECT ON node, latest TO janusd_indexer;
GRANT SELECT, INSERT ON attr_text TO janusd_indexer;
GRANT UPDATE (files,folders,bytes,latest_ns) ON totals TO janusd_indexer;
RESET search_path;
