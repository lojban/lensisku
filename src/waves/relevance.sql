-- $1 query, $2 source, $3 collection, $4 vector (nullable), $5 min similarity,
-- $6 page size, $7 offset. Lexical matches are never capped; semantic candidates
-- are bounded nearest-neighbour lists, not an assertion that every document matches.
WITH scoped AS NOT MATERIALIZED (
    SELECT d.* FROM wave_search_documents d
    WHERE (d.kind <> 'comment' OR can_read_comment(d.source_id, $8::integer)) AND /*CANONICAL*/ AND ($2 = 'all' OR d.source = $2)
      AND ($11::timestamptz IS NULL OR d.edited_at >= $11)
      AND ($12::timestamptz IS NULL OR d.edited_at < $12)
      AND ($3::integer IS NULL OR (d.kind = 'comment' AND EXISTS (
          SELECT 1 FROM comments c JOIN threads t ON t.threadid = c.threadid
          WHERE c.commentid = d.source_id AND t.collection_id = $3)))
), tokens AS (
    -- Escape every regex metacharacter. Apostrophes stay inside words so na does
    -- not count as an exact whole-word match for the Lojban token na'e.
    SELECT regexp_replace(token, '([\\.^$|?*+(){}\[\]])', '\\\1', 'g') AS escaped, position
    FROM regexp_split_to_table(trim($1), '[[:space:]]+') WITH ORDINALITY AS t(token, position)
    WHERE token <> '' ORDER BY position
), q AS (
    SELECT websearch_to_tsquery('simple', $1) AS simple,
           websearch_to_tsquery('english', $1) AS english,
           '%' || replace(replace(replace($1, '\', '\\'), '%', '\%'), '_', '\_') || '%' AS pattern,
           (SELECT '(?<![[:alnum:]_])(?<![[:alnum:]_]'')' || string_agg(escaped, '[[:space:]]+' ORDER BY position) || '(?![[:alnum:]_])(?!''[[:alnum:]_])'
            FROM tokens) AS phrase,
           (SELECT array_agg('(?<![[:alnum:]_])(?<![[:alnum:]_]'')' || escaped || '(?![[:alnum:]_])(?!''[[:alnum:]_])' ORDER BY position) FROM tokens) AS words
), lexical_candidates AS (
    -- Use existing GIN/trigram indexes to retrieve candidates first; regexes
    -- classify these matches, rather than scan the entire archive for each word.
    SELECT d.* FROM scoped d CROSS JOIN q
    WHERE d.search_simple @@ q.simple OR d.search_english @@ q.english
       OR d.title ILIKE q.pattern ESCAPE '\' OR d.body ILIKE q.pattern ESCAPE '\'
       OR d.author ILIKE q.pattern ESCAPE '\'
), classified AS (
    SELECT d.document_id,
        CASE WHEN lower(d.title) = lower($1) THEN 6
             WHEN d.title ~* q.phrase OR d.body ~* q.phrase OR d.author ~* q.phrase THEN 5
             WHEN cardinality(q.words) > 0 AND NOT EXISTS (
                 SELECT 1 FROM unnest(q.words) word
                 WHERE NOT ((d.title || E'\n' || d.body || E'\n' || d.author) ~* word)) THEN 4
             WHEN d.title ILIKE q.pattern ESCAPE '\' OR d.body ILIKE q.pattern ESCAPE '\'
                  OR d.author ILIKE q.pattern ESCAPE '\' THEN 3
             WHEN d.search_simple @@ q.simple THEN 2
             ELSE 1 END AS match_priority,
        CASE WHEN d.title ~* q.phrase THEN 2
             WHEN d.title ILIKE q.pattern ESCAPE '\' THEN 1 ELSE 0 END AS title_priority,
        greatest(ts_rank_cd(d.search_simple, q.simple, 32),
                 ts_rank_cd(d.search_english, q.english, 32)) AS text_score
    FROM lexical_candidates d CROSS JOIN q
), lexical AS (
    SELECT document_id, match_priority,
        row_number() OVER (ORDER BY match_priority DESC, title_priority DESC,
                                   text_score DESC, document_id ASC) AS rank
    FROM classified
), document_nearest AS MATERIALIZED (
    SELECT d.document_id, d.embedding <=> $4::vector AS distance
    FROM wave_search_documents d
    WHERE $4::vector IS NOT NULL AND d.embedding IS NOT NULL
      AND EXISTS (SELECT 1 FROM scoped s WHERE s.document_id = d.document_id)
    ORDER BY d.embedding <=> $4::vector LIMIT 200
), document_ranked AS (
    SELECT document_id, row_number() OVER (ORDER BY distance, document_id) AS rank
    FROM document_nearest WHERE distance <= 1.0 - $5::double precision
), chunk_nearest AS MATERIALIZED (
    SELECT c.document_id, c.chunk_index, c.content, c.embedding <=> $4::vector AS distance
    FROM wave_search_chunks c
    WHERE $4::vector IS NOT NULL
      AND EXISTS (SELECT 1 FROM scoped s WHERE s.document_id = c.document_id)
    ORDER BY c.embedding <=> $4::vector LIMIT 2000
), best_chunk AS (
    -- Many matching paragraphs from one long mail count as one semantic vote.
    SELECT DISTINCT ON (document_id) document_id, content, distance
    FROM chunk_nearest WHERE distance <= 1.0 - $5::double precision
    ORDER BY document_id, distance, chunk_index
), chunk_ranked AS (
    SELECT document_id, row_number() OVER (ORDER BY distance, document_id) AS rank
    FROM best_chunk ORDER BY distance, document_id LIMIT 200
), votes AS (
    SELECT document_id, 2.0 / (60 + rank) AS score FROM lexical
    UNION ALL SELECT document_id, 0.7 / (60 + rank) FROM document_ranked
    UNION ALL SELECT document_id, 1.0 / (60 + rank) FROM chunk_ranked
), fused AS (
    SELECT document_id, sum(score)::double precision AS score FROM votes GROUP BY document_id
), ranked AS (
    SELECT d.*, f.score, coalesce(l.match_priority, 0) AS match_priority,
        l.document_id IS NOT NULL AS lexical_match,
        (dr.document_id IS NOT NULL OR cr.document_id IS NOT NULL) AS semantic_match,
        b.content AS semantic_excerpt,
        coalesce(cc.total_reactions, 0) AS reactions, coalesce(cc.total_replies, 0) AS replies
    FROM fused f JOIN scoped d USING (document_id)
    LEFT JOIN lexical l USING (document_id)
    LEFT JOIN document_ranked dr USING (document_id)
    LEFT JOIN chunk_ranked cr USING (document_id)
    LEFT JOIN best_chunk b USING (document_id)
    LEFT JOIN comment_activity_counters cc ON d.kind = 'comment' AND cc.comment_id = d.source_id
), grouped_mail AS (
    -- An unnamed message remains its own thread. Pick the strongest passage per subject.
    SELECT DISTINCT ON (subject, singleton) document_id
    FROM (
        SELECT r.document_id, r.match_priority, r.score, nullif(btrim(m.cleaned_subject), '') AS subject,
               CASE WHEN nullif(btrim(m.cleaned_subject), '') IS NULL THEN r.document_id END AS singleton
        FROM ranked r JOIN messages m ON m.id = r.source_id WHERE $10::boolean AND r.kind = 'mail'
    ) mail
    ORDER BY subject, singleton, match_priority DESC, score DESC, document_id
), matches AS (
    SELECT r.*, CASE WHEN kind = 'comment' THEN 'discussions' ELSE source END AS category
    FROM ranked r WHERE NOT $10 OR kind <> 'mail' OR document_id IN (SELECT document_id FROM grouped_mail)
), selected AS (
    SELECT * FROM matches WHERE $9::text IS NULL OR category = $9
)
-- Aggregate the page separately so empty/deep pages still return the correct total.
SELECT (SELECT count(*) FROM selected) AS total,
       CASE WHEN $9 IS NOT NULL THEN coalesce((SELECT jsonb_object_agg(category, n)
           FROM (SELECT category, count(*) AS n FROM matches GROUP BY category) counts), '{}'::jsonb) END AS source_counts,
       CASE WHEN $9 IS NOT NULL THEN (SELECT category FROM matches
           ORDER BY match_priority DESC, score DESC, document_id LIMIT 1) END AS best_source,
       coalesce((SELECT jsonb_agg(to_jsonb(page)) FROM (
           SELECT document_id, kind, source_id, source, title, edited_at, score,
                  lexical_match, semantic_match, match_priority,
                  CASE WHEN strpos(lower(body), lower($1)) > 0
                       THEN substring(body FROM greatest(strpos(lower(body), lower($1)) - 120, 1) FOR 500)
                       WHEN to_tsvector('simple', body) @@ q.simple
                       THEN left(ts_headline('simple', body, q.simple,
                           'StartSel="",StopSel="",MaxWords=70,MinWords=20,MaxFragments=1'), 500)
                       WHEN to_tsvector('english', body) @@ q.english
                       THEN left(ts_headline('english', body, q.english,
                           'StartSel="",StopSel="",MaxWords=70,MinWords=20,MaxFragments=1'), 500)
                       ELSE coalesce(semantic_excerpt, substring(body FOR 500)) END AS excerpt
           FROM selected CROSS JOIN q
           ORDER BY /*ORDER*/ LIMIT $6 OFFSET $7
       ) page), '[]'::jsonb) AS hits
