CREATE SCHEMA thread_listing_test;
SET LOCAL search_path = thread_listing_test;
CREATE TABLE messages(id integer PRIMARY KEY, cleaned_subject text, sent_at timestamptz,
    subject text, from_address text, content text);
INSERT INTO messages SELECT n,'topic '||n,'2020-01-01','test',NULL,'body' FROM generate_series(1,125)n;
INSERT INTO messages VALUES (126,'topic 1','2021-01-01','test',NULL,'latest'),(127,'',NULL,NULL,NULL,NULL);
CREATE TABLE threads(threadid integer PRIMARY KEY, collection_id integer, total_comments integer,
    last_comment_id integer, last_comment_time integer, first_comment_subject text,
    first_comment_content jsonb, last_comment_content jsonb, creator_user_id integer,
    last_comment_user_id integer, valsiid integer, definitionid integer);
CREATE TABLE comments(commentid integer PRIMARY KEY, threadid integer, parentid integer,
    commentnum integer, time integer, import_source text);
CREATE TABLE collections(collection_id integer PRIMARY KEY, is_public boolean, user_id integer);
CREATE TABLE users(userid integer PRIMARY KEY, username text);
CREATE TABLE comment_activity_counters(comment_id integer PRIMARY KEY, total_reactions bigint);
CREATE TABLE wiki_articles(page_id integer PRIMARY KEY, namespace integer, markdown text);
CREATE TABLE definitions(definitionid integer PRIMARY KEY, definition text, metadata jsonb);
CREATE TABLE valsi(valsiid integer PRIMARY KEY, word text);
CREATE TABLE wave_search_documents(kind text, source_id integer, source text, edited_at timestamptz,
    title text, PRIMARY KEY(kind,source_id));
INSERT INTO collections VALUES(1,false,42),(2,true,42);
INSERT INTO users VALUES (1,'test-author');
INSERT INTO threads
    SELECT n, CASE n WHEN 2 THEN 1 WHEN 3 THEN 2 END,
           CASE WHEN n=1 THEN 2 ELSE 1 END, n, 1609459200, 'test', '[]',
           '[{"type":"text","data":"test reply"}]', 1,1,NULL,NULL
    FROM generate_series(1,126)n;
INSERT INTO comments
    SELECT n,n,NULL,1,1609459200,CASE WHEN n=3 THEN 'freeforums' END
    FROM generate_series(1,126)n;
INSERT INTO comments VALUES(127,1,NULL,0,1609459100,'jbotcan');
INSERT INTO comment_activity_counters VALUES(1,8),(2,99);
INSERT INTO wiki_articles VALUES(1,0,'mirror');
INSERT INTO definitions VALUES(1,'duplicate','{"mw_page_id":1}'),(2,'native','{}');
INSERT INTO wave_search_documents VALUES ('wiki',1,'wiki','2020-01-01','Mirror'),
    ('native_wiki',1,'wiki','2020-01-01','Mirror'),('native_wiki',2,'wiki',NULL,'Native');
ALTER TABLE threads ADD COLUMN definition_link_id integer;
ALTER TABLE comments ADD COLUMN userid integer DEFAULT 1, ADD COLUMN subject text,
    ADD COLUMN content jsonb DEFAULT '[]';
ALTER TABLE comment_activity_counters ADD COLUMN total_replies bigint DEFAULT 0;
CREATE TABLE comment_bookmarks(comment_id integer, user_id integer);
CREATE TABLE comment_reactions(comment_id integer, user_id integer, reaction text);
INSERT INTO comment_bookmarks VALUES(1,42);
INSERT INTO comment_reactions VALUES(1,42,'test');
