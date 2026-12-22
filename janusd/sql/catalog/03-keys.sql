-- SPDX-License-Identifier: GPL-3.0-or-later

ALTER TABLE archive_block ADD PRIMARY KEY(archive_id,first_entry);
CREATE INDEX block_to_archive ON archive_block(block_id) INCLUDE (archive_id,first_entry);
ALTER TABLE archive_block ADD FOREIGN KEY (archive_id) REFERENCES archive, ADD FOREIGN KEY (block_id) REFERENCES item_block;
ALTER TABLE member ADD PRIMARY KEY (block_id,item_no);
CREATE INDEX version_members ON member(version_id) INCLUDE (block_id,item_no);
ALTER TABLE member ADD FOREIGN KEY (block_id) REFERENCES item_block;




ALTER TABLE file_path ADD PRIMARY KEY (file_id);
CREATE INDEX path_lookup ON file_path USING hash(path_bytes);
ALTER TABLE file_version ADD PRIMARY KEY (version_id);
CREATE INDEX file_versions ON file_version(file_id);
ALTER TABLE payload ADD PRIMARY KEY(payload_id);
ALTER TABLE chunk ADD PRIMARY KEY(chunk_id);
ALTER TABLE extent ADD PRIMARY KEY(payload_id,position);






ALTER TABLE file_path ADD FOREIGN KEY(origin_id) REFERENCES origin;
ALTER TABLE chunk ADD FOREIGN KEY(repo_id) REFERENCES repository;
ALTER TABLE payload ADD FOREIGN KEY(repo_id) REFERENCES repository;
ALTER TABLE extent ADD FOREIGN KEY(chunk_id) REFERENCES chunk, ADD FOREIGN KEY(payload_id) REFERENCES payload;
ALTER TABLE file_version ADD FOREIGN KEY(file_id) REFERENCES file_path, ADD FOREIGN KEY(payload_id) REFERENCES payload, ADD FOREIGN KEY(attr_id) REFERENCES attributes;
ALTER TABLE member ADD FOREIGN KEY(version_id) REFERENCES file_version;
