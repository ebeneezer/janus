-- SPDX-License-Identifier: GPL-3.0-or-later
(c.label ^@ coalesce(fold($2::jsonb#>>'{criteria,name}'),'')
 AND c.path ^@ coalesce(fold($2#>>'{criteria,path}'),'')
 AND (($2#>>'{criteria,kind}') IS NULL OR c.kind=($2#>>'{criteria,kind}')::int)
 AND (($2#>>'{criteria,min}') IS NULL OR c.size>=($2#>>'{criteria,min}')::bigint)
 AND (($2#>>'{criteria,max}') IS NULL OR c.size<=($2#>>'{criteria,max}')::bigint)
 AND (($2#>>'{criteria,modified}') IS NULL OR c.mtime_ns>=($2#>>'{criteria,modified}')::bigint*1000000)
 AND (($2#>>'{criteria,until}') IS NULL OR c.mtime_ns<($2#>>'{criteria,until}')::bigint*1000000))
