-- Let bulk reads join the same policy that single-comment lookups use.
CREATE FUNCTION readable_comment_threads(viewer_id integer)
RETURNS TABLE(threadid integer) LANGUAGE sql STABLE AS $$
    SELECT t.threadid FROM threads t
    LEFT JOIN collections c ON c.collection_id = t.collection_id
    WHERE t.collection_id IS NULL OR c.is_public OR c.user_id = viewer_id;
$$;

CREATE OR REPLACE FUNCTION can_read_comment_thread(thread_id integer, viewer_id integer)
RETURNS boolean LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1 FROM readable_comment_threads(viewer_id) t WHERE t.threadid = thread_id
    );
$$;

CREATE INDEX wave_activity_source ON wave_search_documents
    (source, edited_at DESC NULLS LAST, kind, source_id DESC);
