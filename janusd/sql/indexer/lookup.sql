-- SPDX-License-Identifier: GPL-3.0-or-later
-- Outside any transaction. Publication invalidates candidates by file ID.
CREATE INDEX CONCURRENTLY IF NOT EXISTS criteria_file ON janus_browse.criteria(file_id);
