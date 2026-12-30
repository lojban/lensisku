-- Only compact sort keys enter the combined list. Retrieve bodies for the requested page.
-- $1 source, $2 literal search, $3 inclusive start, $4 exclusive end,
-- $5 viewer, $6 group discussions, $7 limit, $8 offset, $9 sort by title,
-- $10 preview length plus one character to detect truncation.
WITH documents AS NOT MATERIALIZED (
    SELECT d.kind, d.source_id AS id, d.source, d.edited_at AS at_time, visible.threadid,
           CASE WHEN $9::boolean THEN d.title END AS title
    FROM wave_search_documents d
    LEFT JOIN (
        SELECT c.commentid, c.threadid FROM comments c
        JOIN readable_comment_threads($5::integer) t USING (threadid)
        WHERE $1 NOT IN ('mail', 'wiki', 'definitions')
    ) visible ON d.kind = 'comment' AND visible.commentid = d.source_id
    WHERE ($1 = 'all' OR d.source = $1 OR ($1 = 'discussions' AND d.kind IN ('comment','mail')))
      AND ($3::timestamptz IS NULL OR d.edited_at >= $3)
      AND ($4::timestamptz IS NULL OR d.edited_at < $4)
      AND ($2::text IS NULL OR d.title ILIKE $2 OR d.body ILIKE $2)
      AND (d.kind <> 'comment' OR visible.commentid IS NOT NULL)
      AND /*CANONICAL*/
), thread_matches AS (
    -- Blank subjects are independent messages, never one enormous anonymous thread.
    SELECT d.*, nullif(btrim(m.cleaned_subject), '') AS subject
    FROM documents d LEFT JOIN messages m ON d.kind = 'mail' AND m.id = d.id
    WHERE $6 AND d.kind IN ('comment','mail')
), grouped AS (
    SELECT *, count(*) OVER thread AS match_count,
           row_number() OVER thread AS position
    FROM thread_matches
    WINDOW thread AS (PARTITION BY kind, threadid, subject, CASE WHEN subject IS NULL AND threadid IS NULL THEN id END
        ORDER BY at_time DESC NULLS LAST, id DESC
        ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING)
), entities AS MATERIALIZED (
    SELECT kind, id, source, at_time, title, NULL::text AS subject, 1::bigint AS match_count
    FROM documents WHERE NOT $6 OR ($1 IN ('all', 'wiki') AND kind NOT IN ('comment','mail'))
    UNION ALL
    SELECT kind, id, source, at_time, coalesce(subject, title), subject, match_count
    FROM grouped WHERE position = 1
    UNION ALL
    SELECT 'definition', d.definitionid, 'definitions', to_timestamp(d.time),
           CASE WHEN $9 THEN v.word END, NULL, 1
    FROM definitions d JOIN valsi v USING (valsiid)
    WHERE $1 IN ('all', 'definitions') AND v.typeid <> 16
      AND ($3 IS NULL OR to_timestamp(d.time) >= $3)
      AND ($4 IS NULL OR to_timestamp(d.time) < $4)
      AND ($2 IS NULL OR v.word ILIKE $2 OR d.definition ILIKE $2)
), page AS (
    SELECT * FROM entities ORDER BY /*ORDER*/ LIMIT $7 OFFSET $8
)
SELECT totals.*,
       p.kind, p.id, p.source, p.at_time, p.subject, p.match_count,
       coalesce(p.subject, w.title, v.word) AS title,
       -- Search uses plain wiki text. Display the corresponding article Markdown.
       -- Only inspect MIME parts for a page of mail without a plain-text body.
       left(CASE WHEN p.kind = 'wiki' THEN coalesce(article.markdown, w.body)
                 WHEN p.kind = 'mail' AND w.body = '' THEN coalesce(
                     jsonb_path_query_first(mail.parts_json,
                        '$[*] ? (@.mime_type == "text/html").content') #>> '{}', '')
                 ELSE coalesce(w.body, def.definition) END, $10) AS excerpt,
       c.threadid, c.parentid, def.langid, l.tag
FROM (
    SELECT count(*) AS total,
           count(*) FILTER (WHERE kind IN ('comment','mail')) AS discussions,
           count(*) FILTER (WHERE source = 'wiki') AS wiki,
           count(*) FILTER (WHERE kind = 'mail') AS mail
    FROM entities
) totals LEFT JOIN page p ON true
LEFT JOIN wave_search_documents w ON w.kind = p.kind AND w.source_id = p.id
LEFT JOIN wiki_articles article ON p.kind = 'wiki' AND article.page_id = p.id
LEFT JOIN messages mail ON p.kind = 'mail' AND w.body = '' AND mail.id = p.id
LEFT JOIN comments c ON p.kind = 'comment' AND c.commentid = p.id
LEFT JOIN definitions def ON p.kind = 'definition' AND def.definitionid = p.id
LEFT JOIN valsi v ON def.valsiid = v.valsiid
LEFT JOIN languages l ON v.source_langid = l.langid
ORDER BY /*PAGE_ORDER*/
