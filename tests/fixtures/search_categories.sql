-- feed_test starts empty. Roll back extension setup with the fixture.
CREATE EXTENSION IF NOT EXISTS vector WITH SCHEMA public;
CREATE SCHEMA category_test;
SET LOCAL search_path = category_test, public;
CREATE TABLE wave_search_documents(
    document_id bigint, source_id int, kind text, source text, title text, body text,
    author text DEFAULT '', edited_at timestamptz, embedding vector(3),
    search_simple tsvector GENERATED ALWAYS AS (to_tsvector('simple',body)) STORED,
    search_english tsvector GENERATED ALWAYS AS (to_tsvector('english',body)) STORED
);
CREATE TABLE wave_search_chunks(document_id bigint,chunk_index int,content text,embedding vector(3));
CREATE TABLE definitions(definitionid int,metadata jsonb);
CREATE TABLE wiki_articles(page_id int);
CREATE TABLE comments(commentid int,threadid int);
CREATE TABLE threads(threadid int,collection_id int);
CREATE TABLE messages(id int,cleaned_subject text);
CREATE TABLE comment_activity_counters(comment_id int,total_reactions int,total_replies int);
CREATE FUNCTION can_read_comment(int,int) returns boolean language sql stable as 'select $1 <> 7';
INSERT INTO comments VALUES (2,1),(9,1),(7,2);
INSERT INTO messages VALUES (3,'test'),(4,'test'),(5,''),(6,'');
INSERT INTO wave_search_documents(document_id,source_id,kind,source,title,body) values
(1,1,'wiki','wiki','blanu','blanu'),(2,2,'comment','jbotcan','topic','blanu'),(9,9,'comment','jbotcan','reply','blanu'),(7,7,'comment','comments','private','blanu');
INSERT INTO wave_search_documents(document_id,source_id,kind,source,title,body) SELECT n,n,'mail','mail','topic','blanu' FROM generate_series(3,6)n;
INSERT INTO wave_search_documents(document_id,source_id,kind,source,title,body,embedding) VALUES(8,8,'wiki','wiki','blue','blue','[1,0,0]');
