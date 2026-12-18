-- Fingerprint visible row versions in one snapshot, without reading media bytes.
-- Keep these inputs in sync with export_collection_full and load_pdf_images.
WITH items AS MATERIALIZED (
    SELECT item_id, definition_id, xmin AS version
    FROM collection_items WHERE collection_id = $1
), cards AS MATERIALIZED (
    SELECT id, xmin AS version FROM flashcards WHERE collection_id = $1
), levels AS MATERIALIZED (
    SELECT level_id, xmin AS version FROM flashcard_levels WHERE collection_id = $1
), versions(token) AS (
    SELECT concat('i:', i.item_id, ':', i.version, ':', d.xmin, ':', v.xmin, ':', t.xmin)
    FROM items i
    LEFT JOIN definitions d ON d.definitionid = i.definition_id
    LEFT JOIN valsi v USING (valsiid)
    LEFT JOIN valsitypes t ON t.typeid = v.typeid
    UNION ALL SELECT concat('d:', i.item_id, ':', m.xmin)
        FROM items i JOIN definition_images m ON m.definition_id = i.definition_id
    UNION ALL SELECT concat('m:', i.item_id, ':', m.xmin, ':', img.xmin)
        FROM items i JOIN collection_item_images m USING (item_id)
        JOIN collection_images img USING (collection_image_id)
    UNION ALL SELECT concat('s:', i.item_id, ':', s.xmin)
        FROM items i JOIN collection_item_sounds s USING (item_id)
    UNION ALL SELECT concat('a:', i.item_id, ':', a.xmin)
        FROM items i JOIN dialogue_line_sounds a USING (item_id)
    UNION ALL SELECT concat('f:', f.id, ':', f.version, ':', q.xmin)
        FROM cards f LEFT JOIN flashcard_quiz_options q ON q.flashcard_id = f.id
    UNION ALL SELECT concat('l:', level_id, ':', version) FROM levels
    UNION ALL SELECT concat('p:', level_id, ':', p.xmin)
        FROM levels JOIN level_prerequisites p USING (level_id)
    UNION ALL SELECT concat('b:', level_id, ':', b.xmin)
        FROM levels JOIN flashcard_level_items b USING (level_id)
)
SELECT md5(concat(c.xmin, ':', cover.xmin, ':',
    (SELECT string_agg(token, ',' ORDER BY token COLLATE "C") FROM versions)))
FROM collections c LEFT JOIN collection_images cover
    ON cover.collection_image_id = c.cover_collection_image_id
WHERE c.collection_id = $1 AND c.is_public
