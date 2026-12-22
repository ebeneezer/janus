-- SPDX-License-Identifier: GPL-3.0-or-later
SELECT jsonb_build_object(
 'repo',$1::int,
 'origin',$2::int,
 'archive',coalesce((SELECT max(archive_id) FROM catalog.archive),0)+1,
 'version',coalesce((SELECT max(version_id) FROM catalog.file_version),0),
 'attr',coalesce((SELECT max(attr_id) FROM catalog.attributes),0),
 'file',coalesce((SELECT max(file_id) FROM catalog.file_path),0),
 'block',coalesce((SELECT max(block_id) FROM catalog.item_block),0),
 'payload',coalesce((SELECT max(payload_id) FROM catalog.payload),0),
 'chunk',coalesce((SELECT max(chunk_id) FROM catalog.chunk),0))
