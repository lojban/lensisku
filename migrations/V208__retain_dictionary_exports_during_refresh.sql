-- Retain the last successful artifact. Track changes separately, including changes
-- to language pairs whose first export is still being generated.
ALTER TABLE cached_dictionary_exports
ADD COLUMN source_revision bigint NOT NULL DEFAULT 0;

CREATE TABLE dictionary_export_revisions (
    language_tag text NOT NULL,
    source_language_tag text NOT NULL,
    revision bigint NOT NULL,
    PRIMARY KEY (language_tag, source_language_tag)
);

-- The empty pair represents a change affecting all exports. Start one revision
-- ahead of the legacy rows so the next refresh rebuilds them.
INSERT INTO dictionary_export_revisions (language_tag, source_language_tag, revision)
VALUES ('', '', 1);

CREATE FUNCTION dictionary_export_revision(target_tag text, source_tag text)
RETURNS bigint LANGUAGE sql STABLE AS $$
    SELECT COALESCE((
        SELECT revision FROM dictionary_export_revisions
        WHERE language_tag = '' AND source_language_tag = ''
    ), 0) + COALESCE((
        SELECT revision FROM dictionary_export_revisions
        WHERE language_tag = target_tag AND source_language_tag = source_tag
    ), 0);
$$;

CREATE OR REPLACE FUNCTION invalidate_cached_exports_for_valsi_lang(
    p_valsiid integer,
    p_langid integer
) RETURNS void LANGUAGE sql AS $$
    INSERT INTO dictionary_export_revisions (language_tag, source_language_tag, revision)
    SELECT target_lang.tag, source_lang.tag, 1
    FROM valsi v
    JOIN languages source_lang ON source_lang.langid = v.source_langid
    JOIN languages target_lang ON target_lang.langid = p_langid
    WHERE v.valsiid = p_valsiid
    ON CONFLICT (language_tag, source_language_tag)
    DO UPDATE SET revision = dictionary_export_revisions.revision + 1;
$$;

-- Keep rafsi dependency updates and invalidate export revisions without deleting artifacts.
CREATE OR REPLACE FUNCTION invalidate_rafsi_dependents()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'UPDATE' THEN
        IF TG_TABLE_NAME = 'definitions' THEN
            IF OLD.rafsi IS NOT DISTINCT FROM NEW.rafsi AND OLD.valsiid = NEW.valsiid THEN RETURN NEW; END IF;
        ELSE
            IF OLD.rafsi IS NOT DISTINCT FROM NEW.rafsi AND OLD.word = NEW.word AND OLD.typeid = NEW.typeid AND OLD.source_langid IS NOT DISTINCT FROM NEW.source_langid THEN RETURN NEW; END IF;
            IF OLD.rafsi IS NOT DISTINCT FROM NEW.rafsi AND OLD.typeid NOT IN (1, 2, 7, 8) AND NEW.typeid NOT IN (1, 2, 7, 8) THEN RETURN NEW; END IF;
        END IF;
    ELSIF TG_OP = 'INSERT' THEN
        IF NEW.rafsi IS NULL THEN RETURN NEW; END IF;
    ELSE
        IF OLD.rafsi IS NULL THEN RETURN OLD; END IF;
    END IF;
    UPDATE valsi SET cached_decomposition = NULL, canonical_word = NULL,
                     related_expansion_key = NULL, trivial_se_checked = FALSE,
                     typeid = CASE WHEN typeid = 17 THEN 4 ELSE typeid END
    WHERE source_langid = 1 AND typeid IN (4, 17)
      AND (cached_decomposition IS NOT NULL OR canonical_word IS NOT NULL OR trivial_se_checked OR typeid = 17);
    INSERT INTO dictionary_export_revisions (language_tag, source_language_tag, revision)
    VALUES ('', '', 1)
    ON CONFLICT (language_tag, source_language_tag)
    DO UPDATE SET revision = dictionary_export_revisions.revision + 1;
    RETURN COALESCE(NEW, OLD);
END;
$$;
