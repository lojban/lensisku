-- Only visible to the single disposable test connection.
CREATE TEMP TABLE collections AS SELECT 22 collection_id, true is_public, 'sample'::text AS name,
  NULL::text description, NULL::int cover_collection_image_id, 1 user_id,
  now() created_at, now() updated_at, 'off'::text challenge_mode;
CREATE TEMP TABLE collection_items AS SELECT 22 collection_id, 1 item_id, 3 definition_id,
  1 position, now() added_at, NULL::text notes, NULL::text free_content_front,
  NULL::text free_content_back, 1 langid, 1 owner_user_id, NULL::text license,
  false auto_progress, NULL::text script, false is_original, NULL::text canonical_form,
  NULL::jsonb dialogue_voices;
CREATE TEMP TABLE definitions AS SELECT 3 definitionid, 2 valsiid, 'first'::text definition,
  'bacru'::text cached_valsiword, 1 cached_typeid, NULL::text notes, NULL::text jargon;
CREATE TEMP TABLE valsi AS SELECT 2 valsiid, 1 typeid, 'bacru'::text word;
-- Course order intentionally differs from case-insensitive headword order.
INSERT INTO valsi VALUES (4, 2, 'Zvati'), (5, 3, 'abcu');
INSERT INTO definitions (definitionid, valsiid, definition, cached_valsiword, cached_typeid)
VALUES (6, 4, 'last alphabetically', 'Zvati', 2), (7, 5, 'first alphabetically', 'abcu', 3);
INSERT INTO collection_items (collection_id, item_id, definition_id, position)
VALUES (22, 2, 6, 2), (22, 3, 7, 3);
CREATE TEMP TABLE valsitypes(typeid int, descriptor text);
CREATE TEMP TABLE convenientdefinitions(definitionid int, rafsi text, experimental_rafsi text, selmaho text);
CREATE TEMP TABLE users AS SELECT 1 userid, 'example'::text username;
CREATE TEMP TABLE comments(threadid int);
CREATE TEMP TABLE threads(threadid int, collection_id int, definition_link_id int);
CREATE TEMP TABLE definition_images(id int, display_order int, definition_id int, image_data bytea);
CREATE TEMP TABLE collection_images(collection_image_id int, image_data bytea, mime_type text);
CREATE TEMP TABLE collection_item_images(item_id int, collection_image_id int, side text);
CREATE TEMP TABLE collection_item_sounds(item_id int, sound_data bytea, mime_type text);
CREATE TEMP TABLE dialogue_line_sounds(item_id int, line_index int, text_hash text, voice text, sound_data bytea, mime_type text);
CREATE TEMP TABLE flashcards(id int, item_id int, collection_id int, direction text, use_canonical_comparison boolean);
CREATE TEMP TABLE flashcard_quiz_options(flashcard_id int, correct_answer_text text);
CREATE TEMP TABLE flashcard_levels(collection_id int, level_id int, name text, description text, min_cards int, min_success_rate float8, position int);
CREATE TEMP TABLE level_prerequisites(level_id int, prerequisite_id int);
CREATE TEMP TABLE flashcard_level_items(level_id int, flashcard_id int);
