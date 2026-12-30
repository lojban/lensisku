use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::comments::models::Comment;
use crate::mailarchive::Message;
use crate::wiki::dto::{WikiSearchHit, WikiThreadSummary};

#[derive(Debug, Serialize, ToSchema)]
pub struct WaveRelevance {
    /// Visible messages represented by this result after filtering.
    pub match_count: i64,
    /// Reciprocal rank fusion score, not a probability.
    pub score: f64,
    pub lexical_match: bool,
    pub semantic_match: bool,
    /// Plain text from the matching passage, suitable for safe text rendering.
    pub excerpt: String,
}

/// Single search hit: either a comment or a mail message.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum WaveSearchHit {
    Comment {
        comment: Comment,
        #[serde(skip_serializing_if = "Option::is_none")]
        import_source: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        relevance: Option<WaveRelevance>,
    },
    Mail {
        message: Message,
        #[serde(skip_serializing_if = "Option::is_none")]
        relevance: Option<WaveRelevance>,
    },
    Wiki {
        article: WikiSearchHit,
        #[serde(skip_serializing_if = "Option::is_none")]
        relevance: Option<WaveRelevance>,
    },
}

#[derive(Debug, Deserialize, ToSchema, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum SearchCategory {
    Dictionary,
    Discussions,
    Wiki,
    Mail,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct WavesSearchQuery {
    pub from: Option<chrono::DateTime<chrono::Utc>>,
    pub before: Option<chrono::DateTime<chrono::Utc>>,
    pub category: Option<SearchCategory>,
    pub semantic: Option<bool>,
    pub threads: Option<bool>,
    pub search: String,
    #[schema(default = 1)]
    pub page: Option<i64>,
    #[schema(default = 20)]
    pub per_page: Option<i64>,
    /// Defaults to relevance.
    #[schema(default = "relevance")]
    pub sort_by: Option<String>,
    #[schema(default = "desc")]
    pub sort_order: Option<String>,
    /// `all` | `jbotcan` | `freeforums` | `comments` | `mail` | `wiki`
    pub source: Option<String>,
    /// Restrict comment hits to threads attached to this collection. When set, the mail and wiki
    /// halves of the unified search are suppressed because they are not collection-scoped.
    pub collection_id: Option<i32>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WavesSearchResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_counts: Option<std::collections::BTreeMap<String, i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub best_source: Option<String>,
    pub items: Vec<WaveSearchHit>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

/// Summary of a single thread (comment thread or mail thread) for the threads list.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum WaveThreadSummary {
    Comment {
        thread_id: i32,
        comment_id: i32,
        #[serde(skip_serializing_if = "Option::is_none")]
        import_source: Option<String>,
        first_comment_subject: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        first_comment_content: Option<serde_json::Value>,
        username: Option<String>,
        last_comment_username: Option<String>,
        last_activity_time: i32,
        total_replies: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        simple_content: Option<String>,
        valsi_id: Option<i32>,
        definition_id: Option<i32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        valsi_word: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        definition: Option<String>,
        /// Reactions on the last comment in the thread (for sorting / display).
        last_comment_reactions: i64,
        last_comment_parent_id: Option<i32>,
        comment_num: i32,
    },
    Mail {
        cleaned_subject: String,
        subject: Option<String>,
        from_address: Option<String>,
        last_activity_time: i64,
        message_count: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        content_preview: Option<String>,
        /// For unified sort with comment threads (mail has no reactions).
        last_comment_reactions: i64,
    },
    Wiki {
        summary: WikiThreadSummary,
        /// Unix timestamp of `last_edited` (or 0) for unified sort.
        last_activity_time: i64,
        /// Always 0 (wiki has no reactions); kept for unified sort.
        last_comment_reactions: i64,
    },
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct WavesThreadsQuery {
    #[schema(default = 1)]
    pub page: Option<i64>,
    #[schema(default = 20)]
    pub per_page: Option<i64>,
    #[schema(default = "time")]
    pub sort_by: Option<String>,
    #[schema(default = "desc")]
    pub sort_order: Option<String>,
    /// `all` | `jbotcan` | `freeforums` | `comments` | `mail` | `wiki`
    pub source: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WavesThreadsResponse {
    pub items: Vec<WaveThreadSummary>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ListingSource {
    Discussions,
    #[default]
    All,
    Comments,
    Jbotcan,
    Freeforums,
    Wiki,
    Mail,
    Definitions,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ListingSort {
    #[default]
    Newest,
    Oldest,
    Title,
    Reverse,
}

#[derive(Debug, Default, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(default)]
pub struct ListingQuery {
    /// Skip page retrieval and previews when only the totals are needed.
    pub counts_only: bool,
    pub source: ListingSource,
    pub sort: ListingSort,
    pub search: Option<String>,
    pub from: Option<chrono::DateTime<chrono::Utc>>,
    pub before: Option<chrono::DateTime<chrono::Utc>>,
    /// Group matching comments by thread and mail by normalized subject.
    pub threads: bool,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListingItem {
    pub kind: String,
    pub source: String,
    pub id: i32,
    pub title: String,
    pub excerpt: String,
    pub at_time: Option<chrono::DateTime<chrono::Utc>>,
    pub subject: Option<String>,
    pub match_count: i64,
    pub thread_id: Option<i32>,
    pub parent_id: Option<i32>,
    pub langid: Option<i32>,
    pub tag: Option<String>,
    /// Latest edit of a definition or native wiki page, compared with its previous
    /// version. Absent for newly created entries and for non-edit activity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<crate::versions::VersionDiff>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListingResponse {
    /// Visible literal matches by source, present on mixed listings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_counts: Option<std::collections::BTreeMap<String, i64>>,
    pub version: u8,
    pub items: Vec<ListingItem>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}
