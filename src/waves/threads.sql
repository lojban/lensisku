-- Public browsing. Count and page the same compact keys before loading previews.
-- $1 source, $2 sort metric, $3 page size, $4 offset.
-- The root determines the source even when the most recent reply is local.
-- Inline this projection so unfiltered pages look up only the returned roots.
WITH thread_data AS NOT MATERIALIZED (
    SELECT t.*,
           (SELECT c.import_source FROM comments c WHERE c.threadid = t.threadid
            ORDER BY c.time, c.commentid LIMIT 1) AS root_source
    FROM threads t
), candidates AS (
    SELECT 'comment'::text AS kind, t.threadid AS id, NULL::text AS subject,
           to_timestamp(t.last_comment_time) AS activity, t.total_comments::bigint AS replies,
           coalesce(cc.total_reactions, 0)::bigint AS reactions
    FROM thread_data t
    JOIN readable_comment_threads(NULL) visible USING (threadid)
    LEFT JOIN comment_activity_counters cc ON cc.comment_id = t.last_comment_id
    WHERE t.total_comments > 0 AND $1 IN ('all', 'comments', 'jbotcan', 'freeforums')
      AND ($1 = 'all' OR CASE WHEN $1 = 'comments' THEN coalesce(t.root_source, '') NOT IN ('jbotcan','freeforums')
                           ELSE t.root_source = $1 END)
    UNION ALL
    SELECT 'mail', NULL, cleaned_subject, max(sent_at), count(*), 0
    FROM messages
    WHERE $1 IN ('all','mail') AND cleaned_subject <> ''
    GROUP BY cleaned_subject
    UNION ALL
    SELECT d.kind, d.source_id, NULL, d.edited_at, 0, 0
    FROM wave_search_documents d
    WHERE $1 IN ('all','wiki') AND d.source = 'wiki' AND d.kind IN ('wiki','native_wiki')
      AND /*CANONICAL*/
), ranked AS MATERIALIZED (
    SELECT *, CASE $2 WHEN 'replies' THEN replies WHEN 'reactions' THEN reactions END AS metric
    FROM candidates
), page AS (
    SELECT * FROM ranked p ORDER BY /*ORDER*/ LIMIT $3 OFFSET $4
)
SELECT (SELECT count(*) FROM ranked) AS total, p.*, t.root_source AS import_source,
       t.last_comment_id, t.first_comment_subject, t.first_comment_content, t.last_comment_content,
       t.last_comment_time, t.valsiid, t.definitionid, v.word, def.definition,
       creator.username, author.username AS last_username, lc.parentid, lc.commentnum,
       m.subject AS mail_subject, m.from_address, m.preview,
       w.title, a.namespace, a.markdown, native.definition AS native_text
FROM (SELECT 1) anchor LEFT JOIN page p ON true
LEFT JOIN thread_data t ON p.kind = 'comment' AND t.threadid = p.id
LEFT JOIN users creator ON creator.userid = t.creator_user_id
LEFT JOIN users author ON author.userid = t.last_comment_user_id
LEFT JOIN comments lc ON lc.commentid = t.last_comment_id
LEFT JOIN valsi v USING (valsiid)
LEFT JOIN definitions def ON def.definitionid = t.definitionid
LEFT JOIN LATERAL (
    SELECT subject, from_address, left(content, 300) AS preview
    FROM messages WHERE cleaned_subject = p.subject
    ORDER BY sent_at DESC, id DESC LIMIT 1
) m ON p.kind = 'mail'
LEFT JOIN wave_search_documents w ON p.kind IN ('wiki','native_wiki')
    AND w.kind = p.kind AND w.source_id = p.id
LEFT JOIN wiki_articles a ON p.kind = 'wiki' AND a.page_id = p.id
LEFT JOIN definitions native ON p.kind = 'native_wiki' AND native.definitionid = p.id
ORDER BY /*ORDER*/
