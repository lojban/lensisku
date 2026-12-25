-- Minimal source contracts, isolated inside a transaction by the test.
CREATE SCHEMA listing_test;
SET LOCAL search_path = listing_test;
CREATE TABLE comments(commentid integer PRIMARY KEY, threadid integer, parentid integer);
CREATE TABLE messages(id integer PRIMARY KEY, cleaned_subject text, parts_json jsonb);
CREATE TABLE wiki_articles(page_id integer PRIMARY KEY, markdown text);
CREATE TABLE definitions(definitionid integer PRIMARY KEY, valsiid integer, langid integer,
    definition text, metadata jsonb, time integer);
CREATE TABLE valsi(valsiid integer PRIMARY KEY, source_langid integer, typeid integer, word text);
CREATE TABLE languages(langid integer PRIMARY KEY, tag varchar);
CREATE TABLE wave_search_documents(kind text, source_id integer, source text, edited_at timestamptz,
    title text, body text, PRIMARY KEY(kind,source_id));
CREATE TABLE threads(threadid integer PRIMARY KEY, collection_id integer);
CREATE TABLE collections(collection_id integer PRIMARY KEY, is_public boolean, user_id integer);
INSERT INTO collections VALUES (1,false,42),(2,true,42);
INSERT INTO threads VALUES (1,NULL),(2,1),(3,2);
INSERT INTO messages(id,cleaned_subject) SELECT n, CASE WHEN n <= 3 THEN '100%_topic' WHEN n>5 THEN 'topic '||n END
    FROM generate_series(1,125) n;
INSERT INTO wave_search_documents
    SELECT 'mail', id, 'mail', '2020-01-01T00:00:00Z'::timestamptz + id * interval '1 day',
           coalesce(cleaned_subject,''), CASE WHEN id IN (1,2) THEN 'needle' ELSE 'example' END FROM messages;
INSERT INTO comments VALUES (1,1,NULL),(2,2,NULL),(3,3,NULL),(4,1,1);
INSERT INTO wave_search_documents VALUES
    ('comment',1,'jbotcan','2021-01-01','Root','example'),
    ('comment',2,'comments','2021-01-01','Hidden','example'),
    ('comment',3,'freeforums','2021-01-01','Forum','example'),
    ('comment',4,'jbotcan','2021-01-01','Reply','example'),
    ('wiki',1,'wiki','2021-01-01','Page','example'),
    ('native_wiki',1,'wiki','2021-01-01','Page','duplicate'),
    ('native_wiki',2,'wiki',NULL,'Native','example');
INSERT INTO wiki_articles VALUES (1,'**Page** [Link](/papri/Next)');
UPDATE messages SET parts_json='[{"mime_type":"application/octet-stream","content":"ignore"},
    {"mime_type":"text/html","content":"<b>Mail</b>"}]' WHERE id = 125;
UPDATE wave_search_documents SET body='' WHERE kind='mail' AND source_id=125;
UPDATE wave_search_documents SET body='**Text**<br>{coi}' WHERE kind='comment' AND source_id=1;
INSERT INTO languages VALUES (1,'jbo');
INSERT INTO valsi VALUES (1,1,16,'Page'),(2,1,16,'Native'),(3,1,1,'blanu');
INSERT INTO definitions VALUES
    (1,1,1,'duplicate','{"mw_page_id":1}',1609459200),
    (2,2,1,'example','{}',1609459200),
    (3,3,1,repeat('blue ',50)||'$x_{1}$ {blanu}','{}',1609459200);
