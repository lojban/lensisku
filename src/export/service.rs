use crate::error::AppError;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use chrono::DateTime;
use chrono::Utc;
use deadpool_postgres::Pool;
use deadpool_postgres::Transaction;
use log::{error, info};
use std::io::{Cursor, Write};
use tempfile::tempdir;
use tokio::process::Command;
use tokio::time::{timeout, Duration};
use xml::writer::{EventWriter, XmlEvent};
use zip::write::{SimpleFileOptions, ZipWriter};

use super::dictionary_jobs::{Admission, Key, JOBS};
use super::json::{to_string_pretty, to_vec_pretty};
use super::models::CachedExport;
use super::models::CollectionExportItem;
use super::models::DictionaryEntry;
use super::models::NaturalEntry;
use super::models::SearchExportJson;
use super::models::SearchExportQuery;
use super::models::User;
use super::models::ValsiRow;
use super::models::{ExportFormat, ExportOptions, SEARCH_EXPORT_ROW_CAP};
use crate::jbovlaste::KeywordMapping;
use crate::language::{LUJVO_TYPE_NAME, NON_CANONICAL_LUJVO_TYPE_NAME};
use std::collections::HashMap;

/// Dictionary exports keep the classical label `lujvo` for score-suboptimal spellings.
fn export_word_type_label(descriptor: &str) -> &str {
    if descriptor.eq_ignore_ascii_case(NON_CANONICAL_LUJVO_TYPE_NAME) {
        LUJVO_TYPE_NAME
    } else {
        descriptor
    }
}

fn export_word_type_owned(descriptor: String) -> String {
    export_word_type_label(&descriptor).to_string()
}

fn export_word_type_opt(descriptor: Option<String>) -> Option<String> {
    descriptor.map(export_word_type_owned)
}

struct PdfExportImage {
    marker: String,
    data: Vec<u8>,
}

/// Only load images for entries actually included in the rendered export.
fn pdf_image_ids(latex: &str, command: &str) -> Vec<i32> {
    let prefix = format!("\\{command}{{");
    let mut ids: Vec<i32> = latex
        .split(&prefix)
        .skip(1)
        .filter_map(|part| part.split_once('}')?.0.parse().ok())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

async fn load_pdf_images(
    transaction: &Transaction<'_>,
    latex: &str,
    allowed_item_ids: &[i32],
) -> Result<Vec<PdfExportImage>, ExportError> {
    let definition_ids = pdf_image_ids(latex, "definitionimages");
    let item_ids: Vec<i32> = pdf_image_ids(latex, "collectionimages")
        .into_iter()
        .filter(|id| allowed_item_ids.contains(id))
        .collect();
    let mut images = Vec::new();
    if !definition_ids.is_empty() {
        let rows = transaction
            .query(
                "SELECT definition_id, image_data FROM definition_images
                 WHERE definition_id = ANY($1)
                 ORDER BY definition_id, display_order, id",
                &[&definition_ids],
            )
            .await?;
        for row in rows {
            images.push(PdfExportImage {
                marker: format!(
                    "\\definitionimages{{{}}}",
                    row.get::<_, i32>("definition_id")
                ),
                data: row.get("image_data"),
            });
        }
    }
    if !item_ids.is_empty() {
        let rows = transaction
            .query(
                "SELECT cii.item_id, img.image_data
                 FROM collection_item_images cii
                 JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                 WHERE cii.item_id = ANY($1)
                 ORDER BY cii.item_id, cii.side DESC",
                &[&item_ids],
            )
            .await?;
        for row in rows {
            images.push(PdfExportImage {
                marker: format!("\\collectionimages{{{}}}", row.get::<_, i32>("item_id")),
                data: row.get("image_data"),
            });
        }
    }
    Ok(images)
}

fn pdf_image_latex(filename: &str) -> String {
    // A non-floating box reserves the image's full height in the current column.
    // Fill the column unless the picture would be taller than an entire page.
    // The entry macro lets text and pictures break apart when they cannot fit together.
    format!(
        "\n\\par\\smallskip\\noindent\\begin{{minipage}}{{\\linewidth}}\n\\centering\n\\includegraphics[width=\\linewidth,height=\\textheight,keepaspectratio]{{{filename}}}\n\\end{{minipage}}\\par\\smallskip\n"
    )
}

fn materialize_pdf_images(
    latex: &str,
    images: &[PdfExportImage],
    directory: &std::path::Path,
) -> Result<String, ExportError> {
    let mut replacements: HashMap<&str, String> = HashMap::new();
    for (index, image) in images.iter().enumerate() {
        let filename = format!("export-image-{index}.png");
        // Uploaded images are normally WebP, which XeLaTeX cannot embed directly.
        image::load_from_memory(&image.data)?
            .save_with_format(directory.join(&filename), image::ImageFormat::Png)?;
        replacements
            .entry(&image.marker)
            .or_default()
            .push_str(&pdf_image_latex(&filename));
    }
    let mut output = latex.to_string();
    // Walk each marker type once. Replacing individual IDs would rescan the whole
    // dictionary thousands of times, even when most entries have no attachments.
    for command in ["definitionimages", "collectionimages"] {
        let prefix = format!("\\{command}{{");
        let mut rest = output.as_str();
        let mut replaced = String::with_capacity(output.len());
        while let Some(start) = rest.find(&prefix) {
            replaced.push_str(&rest[..start]);
            rest = &rest[start..];
            if let Some(end) = rest.find('}') {
                let marker = &rest[..=end];
                if rest[prefix.len()..end].parse::<i32>().is_ok() {
                    // Empty markers disappear so unillustrated entries retain
                    // normal paragraph flow in \exportentry.
                    if let Some(graphics) = replacements.get(marker) {
                        replaced.push_str(graphics);
                    }
                } else {
                    replaced.push_str(marker);
                }
                rest = &rest[end + 1..];
            } else {
                break;
            }
        }
        replaced.push_str(rest);
        output = replaced;
    }
    Ok(output)
}

async fn generate_pdf(
    latex_content: String,
    images: Vec<PdfExportImage>,
) -> Result<Vec<u8>, ExportError> {
    let dir = tokio::task::spawn_blocking(move || -> Result<_, ExportError> {
        let dir = tempdir()?;
        let source = materialize_pdf_images(&latex_content, &images, dir.path())?;
        std::fs::write(dir.path().join("output.tex"), source)?;
        Ok(dir)
    })
    .await
    .map_err(boxed)??;

    // Collection content is untrusted. Restrict TeX file access and never capture
    // potentially unbounded diagnostics containing the source text.
    let mut command = Command::new("xelatex");
    command
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("openin_any", "p")
        .env("openout_any", "p")
        .args([
            "-interaction=nonstopmode",
            "-halt-on-error",
            "-no-shell-escape",
            "output.tex",
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    let status = timeout(Duration::from_secs(300), command.status())
        .await
        .map_err(boxed)??;
    if !status.success() {
        return Err(format!("xelatex failed with status {status}").into());
    }
    Ok(tokio::fs::read(dir.path().join("output.pdf")).await?)
}

use super::latex::{
    breakable_escape_all, escape_all, format_definition, format_export_text, format_lojban_heading,
    format_meaning, format_natural_heading, format_notes, format_place, format_rafsi,
    format_selmaho, format_valsi, generate_title, latex_footer, latex_header, markboth, sniff_tex,
};

pub async fn verify_language_exists(
    transaction: &mut Transaction<'_>,
    lang: &str,
) -> Result<bool, ExportError> {
    let row = transaction
        .query_one("SELECT COUNT(*) FROM languages WHERE tag = $1", &[&lang])
        .await?;

    Ok(row.get::<_, i64>(0) > 0)
}

pub async fn verify_collection_access(
    transaction: &mut Transaction<'_>,
    collection_id: i32,
    user_id: Option<i32>,
) -> Result<bool, ExportError> {
    let row = transaction
        .query_one(
            "SELECT user_id, is_public FROM collections WHERE collection_id = $1",
            &[&collection_id],
        )
        .await?;

    let is_public: bool = row.get("is_public");
    let owner_id: i32 = row.get("user_id");

    Ok(is_public || user_id == Some(owner_id))
}

const DEFAULT_SOURCE_LANGID: i32 = 1;
const DEFAULT_SOURCE_LANGUAGE_TAG: &str = "jbo";

/// Resolve a language tag to its `(langid, tag)` pair.
/// Defaults to Lojban (`langid = 1`, tag `jbo`) when tag is None or blank.
pub async fn resolve_source_language(
    transaction: &mut Transaction<'_>,
    source_lang: Option<&str>,
) -> Result<(i32, String), ExportError> {
    match source_lang {
        Some(tag) if !tag.is_empty() => {
            let row = transaction
                .query_opt("SELECT langid, tag FROM languages WHERE tag = $1", &[&tag])
                .await?;
            match row {
                Some(r) => Ok((r.get(0), r.get(1))),
                None => Err(ExportError::BadRequest(format!(
                    "Unknown source language tag: {}",
                    tag
                ))),
            }
        }
        _ => Ok((
            DEFAULT_SOURCE_LANGID,
            DEFAULT_SOURCE_LANGUAGE_TAG.to_string(),
        )),
    }
}

/// Typed failures of [`export_with_access_check`], so the controller maps them to
/// HTTP statuses by variant instead of by comparing error strings.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("Export busy")]
    Busy,
    #[error("Invalid language tag")]
    InvalidLanguage,
    #[error("Access denied")]
    AccessDenied,
    /// Client-side problem with an export request (maps to 400).
    #[error("{0}")]
    BadRequest(String),
    /// Requested resource does not exist (maps to 404).
    #[error("{0}")]
    NotFound(String),
    #[error(transparent)]
    Other(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl From<String> for ExportError {
    fn from(msg: String) -> Self {
        ExportError::Other(msg.into())
    }
}

impl From<&str> for ExportError {
    fn from(msg: &str) -> Self {
        ExportError::Other(msg.into())
    }
}

macro_rules! export_error_from {
    ($($t:ty),* $(,)?) => {$(
        impl From<$t> for ExportError {
            fn from(e: $t) -> Self {
                ExportError::Other(Box::new(e))
            }
        }
    )*};
}

export_error_from!(
    tokio_postgres::Error,
    deadpool_postgres::PoolError,
    std::io::Error,
    serde_json::Error,
    xml::writer::Error,
    image::ImageError,
    zip::result::ZipError,
    std::string::FromUtf8Error,
);

impl From<AppError> for ExportError {
    fn from(e: AppError) -> Self {
        ExportError::Other(Box::new(e))
    }
}

fn boxed(e: impl std::error::Error + Send + Sync + 'static) -> ExportError {
    ExportError::Other(Box::new(e))
}

pub type Artifact = (Vec<u8>, String, String);

pub async fn export_with_access_check(
    pool: &Pool,
    lang: &str,
    format: ExportFormat,
    options: &ExportOptions,
    user_id: Option<i32>,
) -> Result<Option<Artifact>, ExportError> {
    let mut client = pool.get().await.map_err(boxed)?;
    let mut transaction = client.transaction().await.map_err(boxed)?;

    if !verify_language_exists(&mut transaction, lang).await? {
        return Err(ExportError::InvalidLanguage);
    }
    if let Some(collection_id) = options.collection_id {
        if !verify_collection_access(&mut transaction, collection_id, user_id).await? {
            return Err(ExportError::AccessDenied);
        }
    }
    let (source_langid, source_language_tag) =
        resolve_source_language(&mut transaction, options.source_lang.as_deref()).await?;

    transaction.commit().await.map_err(boxed)?;
    drop(client);
    if options.background && options.collection_id.is_none() {
        let positive_only = options.positive_scores_only.unwrap_or(true);
        let (_, cached) = dictionary_cache(
            pool,
            lang,
            &source_language_tag,
            format,
            positive_only,
            true,
        )
        .await?;
        if cached.is_some() {
            return Ok(cached);
        }
        let key = Key {
            source: source_language_tag.clone(),
            target: lang.to_owned(),
            format,
            positive_only,
        };
        let render = match JOBS.admit(key) {
            Admission::Pending => return Ok(None),
            Admission::Failed => return Err(ExportError::Busy),
            Admission::Start(render) => render,
        };
        let pool = pool.clone();
        let lang = lang.to_owned();
        let options = options.clone();
        actix_web::rt::spawn(async move {
            // Recheck the cache in case another worker published during admission.
            match export_dictionary(
                &pool,
                &lang,
                format,
                &options,
                None,
                source_langid,
                &source_language_tag,
                true,
            )
            .await
            {
                Ok(_) => render.complete(),
                Err(_) => error!("Background dictionary {format} generation failed"),
            }
        });
        return Ok(None);
    }
    export_dictionary(
        pool,
        lang,
        format,
        options,
        options.collection_id,
        source_langid,
        &source_language_tag,
        true,
    )
    .await
    .map(Some)
}

async fn dictionary_cache(
    pool: &Pool,
    lang: &str,
    source_language_tag: &str,
    format: ExportFormat,
    positive_scores_only: bool,
    use_dictionary_cache: bool,
) -> Result<(i64, Option<Artifact>), ExportError> {
    let format_str = format.to_string();
    let client = pool.get().await?;
    // Read the revision before generation. Any concurrent edit then leaves the newly
    // published file marked for refresh, even when this is the first export for the pair.
    let row = client
        .query_one(
            "SELECT current.revision, cached.content, cached.content_type, cached.filename
             FROM (SELECT dictionary_export_revision($1, $2) AS revision) current
             LEFT JOIN cached_dictionary_exports cached
               ON $5
              AND cached.language_tag = $1
              AND cached.source_language_tag = $2
              AND cached.format = $3
              AND cached.positive_scores_only = $4
              AND cached.source_revision = current.revision
              AND cached.created_at > NOW() - INTERVAL '4 days'",
            &[
                &lang,
                &source_language_tag,
                &format_str,
                &positive_scores_only,
                &use_dictionary_cache,
            ],
        )
        .await?;
    let artifact = row
        .try_get::<_, Option<Vec<u8>>>("content")?
        .map(|content| (content, row.get("content_type"), row.get("filename")));
    Ok((row.try_get("revision")?, artifact))
}

/// Interactive exports can reuse a current-generation artifact for up to four days.
/// The background refresh bypasses reuse and publishes a replacement after generation.
#[allow(clippy::too_many_arguments)]
pub async fn export_dictionary(
    pool: &Pool,
    lang: &str,
    format: ExportFormat,
    options: &ExportOptions,
    collection_id: Option<i32>,
    source_langid: i32,
    source_language_tag: &str,
    use_dictionary_cache: bool,
) -> Result<(Vec<u8>, String, String), ExportError> {
    let positive_scores_only = options.positive_scores_only.unwrap_or(true);

    // For collection exports, bypass cache
    if collection_id.is_some() {
        return generate_export(
            pool,
            lang,
            format,
            options,
            collection_id,
            source_langid,
            source_language_tag,
        )
        .await;
    }

    let (revision, cached) = dictionary_cache(
        pool,
        lang,
        source_language_tag,
        format,
        positive_scores_only,
        use_dictionary_cache,
    )
    .await?;
    if let Some(artifact) = cached {
        return Ok(artifact);
    }
    let format_str = format.to_string();
    let result = generate_export(
        pool,
        lang,
        format,
        options,
        collection_id,
        source_langid,
        source_language_tag,
    )
    .await?;

    // Replace the whole artifact atomically only after generation succeeds.
    // An older generation finishing late must not overwrite a newer one.
    let publication = async {
        let client = pool.get().await?;
        client
            .execute(
                "INSERT INTO cached_dictionary_exports
                 (language_tag, source_language_tag, format, positive_scores_only,
                  source_revision, content, content_type, filename)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                 ON CONFLICT (language_tag, source_language_tag, format, positive_scores_only)
                 DO UPDATE SET
                    source_revision = EXCLUDED.source_revision,
                    content = EXCLUDED.content,
                    content_type = EXCLUDED.content_type,
                    filename = EXCLUDED.filename,
                    created_at = CURRENT_TIMESTAMP
                 WHERE cached_dictionary_exports.source_revision <= EXCLUDED.source_revision",
                &[
                    &lang,
                    &source_language_tag,
                    &format_str,
                    &positive_scores_only,
                    &revision,
                    &result.0,
                    &result.1,
                    &result.2,
                ],
            )
            .await?;
        Ok::<(), ExportError>(())
    }
    .await;
    if let Err(error) = publication {
        if options.background {
            return Err(error);
        }
        error!("Failed to cache {} export for {}: {}", format, lang, error);
    }

    Ok(result)
}

fn zip_tsv_content(tsv_content: &str, filename: &str) -> Result<Vec<u8>, ExportError> {
    zip_tsv_files(&[(filename, tsv_content)])
}

fn zip_tsv_files(files: &[(&str, &str)]) -> Result<Vec<u8>, ExportError> {
    let mut zip_buffer = Vec::new();
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut zip_buffer));
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        for (filename, tsv_content) in files {
            if tsv_content.is_empty() {
                continue;
            }
            zip.start_file(*filename, options)?;
            zip.write_all(tsv_content.as_bytes())?;
        }
        zip.finish()?;
    }
    Ok(zip_buffer)
}

fn build_export_filename(
    collection_id: Option<i32>,
    source_language_tag: &str,
    lang: &str,
    extension: &str,
) -> String {
    match collection_id {
        Some(id) => format!("collection-{}-{}.{}", id, lang, extension),
        None => format!("dictionary-{}-{}.{}", source_language_tag, lang, extension),
    }
}

async fn generate_export(
    pool: &Pool,
    lang: &str,
    format: ExportFormat,
    options: &ExportOptions,
    collection_id: Option<i32>,
    source_langid: i32,
    source_language_tag: &str,
) -> Result<(Vec<u8>, String, String), ExportError> {
    let filename = build_export_filename(
        collection_id,
        source_language_tag,
        lang,
        format.file_extension(),
    );
    let content_type = format.content_type().to_string();

    let mut client = pool.get().await?;
    let mut transaction = client.transaction().await?;

    let content = match format {
        ExportFormat::Pdf => {
            let latex = generate_latex(
                &mut transaction,
                lang,
                options,
                collection_id,
                source_langid,
            )
            .await?;
            let allowed_item_ids: Vec<i32> = if let Some(collection_id) = collection_id {
                transaction
                    .query(
                        "SELECT item_id FROM collection_items WHERE collection_id = $1",
                        &[&collection_id],
                    )
                    .await?
                    .iter()
                    .map(|row| row.get(0))
                    .collect()
            } else {
                Vec::new()
            };
            let images = load_pdf_images(&transaction, &latex, &allowed_item_ids).await?;
            transaction.commit().await?;
            drop(client);
            generate_pdf(latex, images).await?
        }
        ExportFormat::LaTeX => {
            let latex = generate_latex(
                &mut transaction,
                lang,
                options,
                collection_id,
                source_langid,
            )
            .await?;
            transaction.commit().await?;
            latex.into_bytes()
        }
        ExportFormat::Xml => {
            let xml = generate_xml(
                &mut transaction,
                lang,
                options,
                collection_id,
                source_langid,
            )
            .await?;
            transaction.commit().await?;
            xml.into_bytes()
        }
        ExportFormat::Json => {
            let json = generate_json(
                &mut transaction,
                lang,
                options,
                collection_id,
                source_langid,
            )
            .await?;
            transaction.commit().await?;
            json.into_bytes()
        }
        ExportFormat::Tsv => {
            let tsv = generate_tsv(
                &mut transaction,
                lang,
                options,
                collection_id,
                source_langid,
            )
            .await?;
            transaction.commit().await?;
            // Determine the TSV filename (without .zip extension)
            let tsv_filename =
                build_export_filename(collection_id, source_language_tag, lang, "tsv");
            zip_tsv_content(&tsv, &tsv_filename)?
        }
    };

    Ok((content, content_type, filename))
}

async fn fetch_keywords_for_export(
    transaction: &mut Transaction<'_>,
    def_ids: &[i32],
) -> Result<
    (
        HashMap<i32, Vec<KeywordMapping>>, // Gloss keywords
        HashMap<i32, Vec<KeywordMapping>>, // Place keywords
    ),
    ExportError,
> {
    let mut gloss_map: HashMap<i32, Vec<KeywordMapping>> = HashMap::new();
    let mut place_map: HashMap<i32, Vec<KeywordMapping>> = HashMap::new();

    if def_ids.is_empty() {
        return Ok((gloss_map, place_map));
    }

    // Fetch gloss keywords (place = 0)
    let gloss_rows = transaction
        .query(
            "SELECT k.definitionid, n.word, n.meaning
             FROM keywordmapping k
             JOIN natlangwords n ON k.natlangwordid = n.wordid
             WHERE k.definitionid = ANY($1) AND k.place = 0",
            &[&def_ids],
        )
        .await?;

    for row in gloss_rows {
        let def_id: i32 = row.get("definitionid");
        let mapping = KeywordMapping {
            word: row.get("word"),
            meaning: row.get("meaning"),
        };
        gloss_map.entry(def_id).or_default().push(mapping);
    }

    // Fetch place keywords (place > 0)
    let place_rows = transaction
        .query(
            "SELECT k.definitionid, n.word, n.meaning
             FROM keywordmapping k
             JOIN natlangwords n ON k.natlangwordid = n.wordid
             WHERE k.definitionid = ANY($1) AND k.place > 0
             ORDER BY k.definitionid, k.place",
            &[&def_ids],
        )
        .await?;

    for row in place_rows {
        let def_id: i32 = row.get("definitionid");
        let mapping = KeywordMapping {
            word: row.get("word"),
            meaning: row.get("meaning"),
        };
        place_map.entry(def_id).or_default().push(mapping);
    }

    Ok((gloss_map, place_map))
}

async fn generate_xml(
    transaction: &mut Transaction<'_>,
    lang: &str,
    options: &ExportOptions,
    collection_id: Option<i32>,
    source_langid: i32,
) -> Result<String, ExportError> {
    if let Some(id) = collection_id {
        // Handle collection export
        let query = "
            SELECT
                ci.item_id, ci.definition_id, ci.notes as collection_note, ci.position,
                ci.free_content_front, ci.free_content_back, 
                ci.langid as language_id, ci.owner_user_id, ci.license,
                v.word, d.definition, d.notes as definition_notes, d.jargon, t.descriptor as word_type,
                c.rafsi, c.experimental_rafsi, c.selmaho,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_mime,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_mime
            FROM collection_items ci
            LEFT JOIN definitions d ON ci.definition_id = d.definitionid
            LEFT JOIN valsi v ON d.valsiid = v.valsiid
            LEFT JOIN valsitypes t ON v.typeid = t.typeid
            LEFT JOIN convenientdefinitions c ON c.definitionid = d.definitionid
            WHERE ci.collection_id = $1
            ORDER BY lower(COALESCE(v.word, ci.free_content_front)) NULLS LAST, ci.position, ci.item_id";

        let rows = transaction.query(query, &[&id]).await?;

        let entries: Vec<CollectionExportItem> = rows
            .into_iter()
            .map(|row| {
                let front_image_url =
                    row.get::<_, Option<Vec<u8>>>("front_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("front_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });
                let back_image_url =
                    row.get::<_, Option<Vec<u8>>>("back_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("back_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });
                CollectionExportItem::from_row(row, front_image_url, back_image_url)
            })
            .collect();
        return Ok(to_string_pretty(&entries)?);
    }

    if let Some(id) = collection_id {
        // Handle collection export
        let query = "
            SELECT
                ci.item_id, ci.definition_id, ci.notes as collection_note, ci.position,
                ci.free_content_front, ci.free_content_back, 
                ci.langid as language_id, ci.owner_user_id, ci.license,
                v.word, d.definition, d.notes as definition_notes, d.jargon, t.descriptor as word_type,
                c.rafsi, c.experimental_rafsi, c.selmaho,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_mime,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_mime
            FROM collection_items ci
            LEFT JOIN definitions d ON ci.definition_id = d.definitionid
            LEFT JOIN valsi v ON d.valsiid = v.valsiid
            LEFT JOIN valsitypes t ON v.typeid = t.typeid
            LEFT JOIN convenientdefinitions c ON c.definitionid = d.definitionid -- For rafsi/selmaho if needed
            WHERE ci.collection_id = $1
            ORDER BY lower(COALESCE(v.word, ci.free_content_front)) NULLS LAST, ci.position, ci.item_id";

        let rows = transaction.query(query, &[&id]).await?;

        let entries: Vec<CollectionExportItem> = rows
            .into_iter()
            .map(|row| {
                let front_image_url =
                    row.get::<_, Option<Vec<u8>>>("front_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("front_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });
                let back_image_url =
                    row.get::<_, Option<Vec<u8>>>("back_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("back_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });

                CollectionExportItem::from_row(row, front_image_url, back_image_url)
            })
            .collect();
        return Ok(to_string_pretty(&entries)?);
    }

    let mut writer = EventWriter::new(Cursor::new(Vec::new()));

    writer.write(XmlEvent::StartDocument {
        version: xml::common::XmlVersion::Version10,
        encoding: Some("UTF-8"),
        standalone: None,
    })?;

    writer.write(XmlEvent::start_element("dictionary"))?;

    let lang_info = transaction
        .query_one(
            "SELECT langid, tag, realname FROM languages WHERE tag = $1",
            &[&lang],
        )
        .await?;

    writer.write(XmlEvent::start_element("metadata"))?;
    writer.write(XmlEvent::start_element("language"))?;
    writer.write(XmlEvent::Characters(
        &lang_info.get::<_, String>("realname"),
    ))?;
    writer.write(XmlEvent::end_element())?;
    writer.write(XmlEvent::end_element())?;

    let positive_scores_only = options.positive_scores_only.unwrap_or(true);

    let collection_join = collection_id
        .map(|_| "JOIN collection_items ci ON ci.definition_id = bd.definitionid")
        .unwrap_or("");
    let collection_condition = collection_id
        .map(|id| format!("AND ci.collection_id = {}", id))
        .unwrap_or_default();

    let query = format!(
        "SELECT v.word, bd.definitionid, c.rafsi, c.experimental_rafsi, c.selmaho, c.definition,
                c.notes, d.jargon, t.descriptor, bd.score
         FROM export_best_definitions($1, $3) bd
         JOIN valsi v ON v.valsiid = bd.valsiid
         JOIN convenientdefinitions c ON c.definitionid = bd.definitionid
         JOIN definitions d ON d.definitionid = bd.definitionid
         JOIN valsitypes t ON t.typeid = v.typeid
         {}
         WHERE v.source_langid = $2 {}
         ORDER BY lower(v.word)",
        collection_join, collection_condition
    );

    let langid = lang_info.get::<_, i32>("langid");
    let rows = transaction
        .query(&query, &[&langid, &source_langid, &positive_scores_only])
        .await?;

    // Collect all definition IDs
    let def_ids: Vec<i32> = rows
        .iter()
        .map(|row| row.get::<_, i32>("definitionid"))
        .collect();

    // Fetch gloss keywords and place keywords for all definitions
    let (gloss_map, place_map) = fetch_keywords_for_export(transaction, &def_ids).await?;

    writer.write(XmlEvent::start_element("entries"))?;
    for row in rows.iter() {
        let definition_id: i32 = row.get("definitionid");
        let gloss_keywords = gloss_map.get(&definition_id);
        let place_keywords = place_map.get(&definition_id);

        writer.write(XmlEvent::start_element("entry"))?;

        writer.write(XmlEvent::start_element("word"))?;
        writer.write(XmlEvent::Characters(&row.get::<_, String>("word")))?;
        writer.write(XmlEvent::end_element())?;

        writer.write(XmlEvent::start_element("type"))?;
        writer.write(XmlEvent::Characters(export_word_type_label(
            &row.get::<_, String>("descriptor"),
        )))?;
        writer.write(XmlEvent::end_element())?;

        if let Some(rafsi) = row.get::<_, Option<String>>("rafsi") {
            writer.write(XmlEvent::start_element("rafsi"))?;
            writer.write(XmlEvent::Characters(&rafsi))?;
            writer.write(XmlEvent::end_element())?;
        }

        if let Some(rafsi) = row.get::<_, Option<String>>("experimental_rafsi") {
            writer.write(XmlEvent::start_element("experimental_rafsi"))?;
            writer.write(XmlEvent::Characters(&rafsi))?;
            writer.write(XmlEvent::end_element())?;
        }

        if let Some(selmaho) = row.get::<_, Option<String>>("selmaho") {
            writer.write(XmlEvent::start_element("selmaho"))?;
            writer.write(XmlEvent::Characters(&selmaho))?;
            writer.write(XmlEvent::end_element())?;
        }

        writer.write(XmlEvent::start_element("definition"))?;
        writer.write(XmlEvent::Characters(&row.get::<_, String>("definition")))?;
        writer.write(XmlEvent::end_element())?;

        if let Some(notes) = row.get::<_, Option<String>>("notes") {
            writer.write(XmlEvent::start_element("notes"))?;
            writer.write(XmlEvent::Characters(&notes))?;
            writer.write(XmlEvent::end_element())?;
        }

        if let Some(jargon) = row.get::<_, Option<String>>("jargon") {
            if !jargon.is_empty() {
                writer.write(XmlEvent::start_element("jargon"))?;
                writer.write(XmlEvent::Characters(&jargon))?;
                writer.write(XmlEvent::end_element())?;
            }
        }

        writer.write(XmlEvent::start_element("score"))?;
        writer.write(XmlEvent::Characters(
            &row.get::<_, i64>("score").to_string(),
        ))?;
        writer.write(XmlEvent::end_element())?;

        // Add gloss keywords
        if let Some(gloss_keywords) = gloss_keywords {
            if !gloss_keywords.is_empty() {
                writer.write(XmlEvent::start_element("gloss_keywords"))?;
                for keyword in gloss_keywords {
                    writer.write(XmlEvent::start_element("keyword"))?;
                    writer.write(XmlEvent::start_element("word"))?;
                    writer.write(XmlEvent::Characters(&keyword.word))?;
                    writer.write(XmlEvent::end_element())?;
                    if let Some(meaning) = &keyword.meaning {
                        writer.write(XmlEvent::start_element("meaning"))?;
                        writer.write(XmlEvent::Characters(meaning))?;
                        writer.write(XmlEvent::end_element())?;
                    }
                    writer.write(XmlEvent::end_element())?;
                }
                writer.write(XmlEvent::end_element())?;
            }
        }

        // Add place keywords
        if let Some(place_keywords) = place_keywords {
            if !place_keywords.is_empty() {
                writer.write(XmlEvent::start_element("place_keywords"))?;
                for keyword in place_keywords {
                    writer.write(XmlEvent::start_element("keyword"))?;
                    writer.write(XmlEvent::start_element("word"))?;
                    writer.write(XmlEvent::Characters(&keyword.word))?;
                    writer.write(XmlEvent::end_element())?;
                    if let Some(meaning) = &keyword.meaning {
                        writer.write(XmlEvent::start_element("meaning"))?;
                        writer.write(XmlEvent::Characters(meaning))?;
                        writer.write(XmlEvent::end_element())?;
                    }
                    writer.write(XmlEvent::end_element())?;
                }
                writer.write(XmlEvent::end_element())?;
            }
        }

        writer.write(XmlEvent::end_element())?;
    }
    writer.write(XmlEvent::end_element())?;
    writer.write(XmlEvent::end_element())?;

    let result = writer.into_inner().into_inner();
    String::from_utf8(result).map_err(|e| e.into())
}

// Helper function to create CollectionExportItem from a row
impl CollectionExportItem {
    fn from_row(
        row: tokio_postgres::Row,
        front_image_url: Option<String>,
        back_image_url: Option<String>,
    ) -> Self {
        CollectionExportItem {
            item_id: row.get("item_id"),
            position: row.get("position"),
            collection_note: row.get("collection_note"),
            definition_id: row.get("definition_id"),
            word: row.get("word"),
            word_type: export_word_type_opt(row.get("word_type")),
            rafsi: row.get("rafsi"),
            experimental_rafsi: row.try_get("experimental_rafsi").ok().flatten(),
            selmaho: row.get("selmaho"),
            language_id: row.get("language_id"),
            owner_user_id: row.get("owner_user_id"),
            license: row.get("license"),
            definition: row.get("definition"),
            definition_notes: row.get("definition_notes"),
            jargon: row.get("jargon"),
            free_content_front: row.get("free_content_front"),
            free_content_back: row.get("free_content_back"),
            front_image_url,
            back_image_url,
            sound_url: None,
            direction: None, // only set in full collection export
            level_index: None,
            position_in_level: None,
            ..Default::default()
        }
    }
}

async fn generate_latex(
    transaction: &mut Transaction<'_>,
    lang: &str,
    options: &ExportOptions,
    collection_id: Option<i32>,
    source_langid: i32,
) -> Result<String, ExportError> {
    let lang_row = transaction
        .query_one(
            "SELECT tag, realname FROM languages WHERE tag = $1",
            &[&lang],
        )
        .await?;

    let lang_realname: String = lang_row.get("realname");
    let escaped_lang = escape_all(&lang_realname);

    let mut title = generate_title(&escaped_lang, collection_id);
    if let Some(id) = collection_id {
        let collection_name = transaction
            .query_one(
                "SELECT name FROM collections WHERE collection_id = $1",
                &[&id],
            )
            .await?
            .get::<_, String>("name");
        title = format!("{} - {}", title, escape_all(&collection_name));
    }

    let content = if let Some(cid) = collection_id {
        // Generate LaTeX specifically for a collection
        generate_collection_latex(transaction, lang, cid, source_langid).await?
    } else {
        // Generate standard dictionary chapters
        generate_chapters(
            transaction,
            lang,
            &escaped_lang,
            None,
            options,
            source_langid,
        )
        .await?
    };

    Ok(format!(
        "{}\n{}\n{}",
        latex_header(&title, lang),
        content,
        latex_footer()
    ))
}

async fn generate_chapters(
    transaction: &mut Transaction<'_>,
    lang: &str,
    escaped_lang: &str,
    collection_id: Option<i32>,
    options: &ExportOptions,
    source_langid: i32,
) -> Result<String, ExportError> {
    let lang_id: i32 = transaction
        .query_one("SELECT langid FROM languages WHERE tag = $1", &[&lang])
        .await?
        .get(0);

    if escaped_lang == "lojban" {
        generate_lojban_chapter(
            transaction,
            lang_id,
            lang,
            "lo smuni be bau la .lojban.",
            collection_id,
            options,
            source_langid,
        )
        .await
    } else {
        generate_lojban_and_natural_chapters(
            transaction,
            lang_id,
            lang,
            escaped_lang,
            collection_id,
            options,
            source_langid,
        )
        .await
    }
}

async fn generate_lojban_chapter(
    transaction: &mut Transaction<'_>,
    lang_id: i32,
    lang: &str,
    title: &str,
    collection_id: Option<i32>,
    options: &ExportOptions,
    source_langid: i32,
) -> Result<String, ExportError> {
    let entries = generate_lojban_entries(
        transaction,
        lang_id,
        lang,
        collection_id,
        options,
        source_langid,
    )
    .await?;
    Ok(format!("\\chapter{{{}}}{}", title, entries))
}

async fn generate_collection_latex(
    transaction: &mut Transaction<'_>,
    lang: &str, // lang tag needed for escape_tex logic
    collection_id: i32,
    _source_langid: i32,
) -> Result<String, ExportError> {
    let mut entries = String::new();

    let query = "
        SELECT
            ci.item_id, ci.definition_id, ci.notes as collection_note, ci.position,
            ci.free_content_front, ci.free_content_back,
            v.word, d.definition, d.notes as definition_notes, t.descriptor as word_type,
            c.rafsi, c.experimental_rafsi, c.selmaho
        FROM collection_items ci
        LEFT JOIN definitions d ON ci.definition_id = d.definitionid
        LEFT JOIN valsi v ON d.valsiid = v.valsiid
        LEFT JOIN valsitypes t ON v.typeid = t.typeid
        LEFT JOIN convenientdefinitions c ON c.definitionid = d.definitionid
        WHERE ci.collection_id = $1
        ORDER BY lower(COALESCE(v.word, ci.free_content_front)) NULLS LAST, ci.position, ci.item_id";

    let rows = transaction.query(query, &[&collection_id]).await?;

    for row in rows {
        let mut images = format!("\\collectionimages{{{}}}", row.get::<_, i32>("item_id"));
        let (text, word) = if let Some(id) = row.get::<_, Option<i32>>("definition_id") {
            let valsi_row = ValsiRow::from_collection_row(&row)?;
            images.insert_str(0, &format!("\\definitionimages{{{id}}}"));
            (
                format_lojban_entry_text(&valsi_row, lang),
                Some(valsi_row.word),
            )
        } else {
            (format_free_content_entry(&row, lang), None)
        };
        entries.push_str(&format_image_entry(&text, &images, word.as_deref()));
    }

    Ok(entries)
}

fn format_image_entry(text: &str, images: &str, word: Option<&str>) -> String {
    let marks = word.map(|w| markboth(&escape_all(w))).unwrap_or_default();
    format!("\n\n\\exportentry{{{images}}}{{{text}}}{marks}")
}

fn format_lojban_entry(valsi_row: &ValsiRow, lang: &str) -> String {
    let images = valsi_row
        .definition_id
        .map(|id| format!("\\definitionimages{{{id}}}"))
        .unwrap_or_default();
    format_image_entry(
        &format_lojban_entry_text(valsi_row, lang),
        &images,
        Some(&valsi_row.word),
    )
}

fn format_lojban_entry_text(valsi_row: &ValsiRow, lang: &str) -> String {
    let mut entry = format_lojban_heading(&valsi_row.word, &valsi_row.descriptor);
    entry.push_str(&format_rafsi(&valsi_row.rafsi));
    if let Some(proposals) = &valsi_row.experimental_rafsi {
        entry.push_str(&format!(
            "\\enspace {{\\small Experimental rafsi: {}}} ",
            escape_all(proposals)
        ));
    }
    entry.push_str(&format_selmaho(&valsi_row.selmaho));
    entry.push_str(&format_definition(&valsi_row.definition, lang));
    entry.push_str(&format_notes(&valsi_row.notes));
    if let Some(note) = &valsi_row.collection_note {
        if !note.is_empty() {
            entry.push_str(&format_collection_note(note));
        }
    }
    entry
}

// Helper to create ValsiRow from collection item row
impl ValsiRow {
    fn from_collection_row(row: &tokio_postgres::Row) -> Result<Self, ExportError> {
        Ok(ValsiRow {
            definition_id: row.try_get("definition_id")?,
            word: row.try_get("word")?,
            rafsi: row.try_get("rafsi")?,
            experimental_rafsi: row.try_get("experimental_rafsi").ok().flatten(),
            selmaho: row.try_get("selmaho")?,
            definition: row.try_get("definition")?,
            notes: row.try_get("definition_notes")?, // Use definition_notes alias
            collection_note: row.try_get("collection_note")?,
            descriptor: export_word_type_owned(row.try_get("word_type")?), // Use word_type alias
        })
    }
}

fn format_free_content_entry(row: &tokio_postgres::Row, lang: &str) -> String {
    let front = row
        .get::<_, Option<String>>("free_content_front")
        .unwrap_or_default();
    let back = row
        .get::<_, Option<String>>("free_content_back")
        .unwrap_or_default();
    let note: Option<String> = row.get("collection_note");
    format_free_content_parts(&front, &back, note.as_deref(), lang)
}

fn format_free_content_parts(front: &str, back: &str, note: Option<&str>, lang: &str) -> String {
    format!(
        "\n\n{{\\sffamily\\bfseries {}}} \\enspace {} {}",
        breakable_escape_all(front),
        format_definition(back, lang),
        format_collection_note(note.unwrap_or_default())
    )
}

fn replace_newlines(s: &str) -> String {
    s.replace(['\n', '\r'], " ")
}

fn format_collection_note(note: &str) -> String {
    if !note.is_empty() {
        let full_escape = !sniff_tex(note);
        format!(
            " \\textbf{{Collection note:}} {}",
            format_export_text(note, false, full_escape)
        )
    } else {
        String::new()
    }
}

async fn generate_lojban_and_natural_chapters(
    transaction: &mut Transaction<'_>,
    lang_id: i32,
    lang: &str,
    escaped_lang: &str,
    collection_id: Option<i32>,
    options: &ExportOptions,
    source_langid: i32,
) -> Result<String, ExportError> {
    let (vlaste_from_jbo, vlaste_to_jbo) = if collection_id.is_some() {
        (
            "fanva fo la .lojban.".to_string(),
            "fanva fi la .lojban.".to_string(),
        )
    } else {
        (
            format!("fanva fi la'o zoi {} zoi", escaped_lang),
            format!("fanva fo la'o zoi {} zoi", escaped_lang),
        )
    };

    let lojban_chapter = generate_lojban_chapter(
        transaction,
        lang_id,
        lang,
        &vlaste_from_jbo,
        collection_id,
        options,
        source_langid,
    )
    .await?;

    // Check if there are any natural language entries before generating that chapter
    let has_natural_entries =
        check_natural_entries(transaction, lang_id, collection_id, options, source_langid).await?;

    if has_natural_entries {
        let natural_chapter =
            generate_natural_chapter(transaction, lang_id, collection_id, options, source_langid)
                .await?;
        Ok(format!(
            "{}\n\\chapter{{{}}}{}",
            lojban_chapter, vlaste_to_jbo, natural_chapter
        ))
    } else {
        Ok(lojban_chapter)
    }
}

async fn check_natural_entries(
    transaction: &mut Transaction<'_>,
    lang_id: i32,
    collection_id: Option<i32>,
    options: &ExportOptions,
    source_langid: i32,
) -> Result<bool, ExportError> {
    let positive_scores_only = options.positive_scores_only.unwrap_or(true);

    let collection_join = collection_id
        .map(|_| "JOIN collection_items ci ON ci.definition_id = bd.definitionid")
        .unwrap_or("");
    let collection_condition = collection_id
        .map(|id| format!("AND ci.collection_id = {}", id))
        .unwrap_or_default();

    let query = format!(
        "SELECT EXISTS (
            SELECT 1
            FROM export_best_definitions($1, $3) bd
            JOIN valsi v ON v.valsiid = bd.valsiid
            JOIN natlangwordbestplaces nlwbp ON nlwbp.definitionid = bd.definitionid
            JOIN natlangwords nlw ON nlw.wordid = nlwbp.wordid
            {}
            WHERE v.source_langid = $2 {}
              AND (nlwbp.score > 0 OR $3 = false)
              AND EXISTS (
                  SELECT 1
                  FROM keywordmapping km
                  WHERE km.natlangwordid = nlw.wordid AND km.definitionid = nlwbp.definitionid
              )
        )",
        collection_join, collection_condition
    );

    let row = transaction
        .query_one(&query, &[&lang_id, &source_langid, &positive_scores_only])
        .await?;
    Ok(row.get(0))
}

async fn generate_lojban_entries(
    transaction: &mut Transaction<'_>,
    lang_id: i32,
    lang: &str,
    collection_id: Option<i32>,
    options: &ExportOptions,
    source_langid: i32,
) -> Result<String, ExportError> {
    let mut entries = String::new();
    let positive_scores_only = options.positive_scores_only.unwrap_or(true);

    let collection_join = collection_id
        .map(|_| "JOIN collection_items ci ON ci.definition_id = bd.definitionid")
        .unwrap_or("");
    let collection_note_select = collection_id
        .map(|_| ", ci.notes as collection_note")
        .unwrap_or(", NULL as collection_note");
    let collection_condition = collection_id
        .map(|id| format!("AND ci.collection_id = {}", id))
        .unwrap_or_default();

    let query = format!(
        "SELECT bd.definitionid, v.word, c.rafsi, c.experimental_rafsi, c.selmaho, c.definition,
                c.notes, t.descriptor{}
         FROM export_best_definitions($1, $3) bd
         JOIN valsi v ON v.valsiid = bd.valsiid
         JOIN convenientdefinitions c ON c.definitionid = bd.definitionid
         JOIN valsitypes t ON t.typeid = v.typeid
         {}
         WHERE v.source_langid = $2 {}
         ORDER BY lower(v.word)",
        collection_note_select, collection_join, collection_condition
    );

    let params: Vec<&(dyn postgres_types::ToSql + Sync)> =
        vec![&lang_id, &source_langid, &positive_scores_only];

    let rows = transaction.query(&query, &params[..]).await?;

    for row in rows {
        let valsi_row = ValsiRow {
            definition_id: Some(row.get("definitionid")),
            word: row.get("word"),
            rafsi: row.get("rafsi"),
            experimental_rafsi: row.try_get("experimental_rafsi").ok().flatten(),
            selmaho: row.get("selmaho"),
            definition: row.get("definition"),
            notes: row.get("notes"),
            collection_note: row.get("collection_note"),
            descriptor: export_word_type_owned(row.get("descriptor")),
        };
        entries.push_str(&format_lojban_entry(&valsi_row, lang));
    }

    Ok(entries)
}

async fn generate_natural_chapter(
    transaction: &mut Transaction<'_>,
    lang_id: i32,
    collection_id: Option<i32>,
    options: &ExportOptions,
    source_langid: i32,
) -> Result<String, ExportError> {
    let positive_scores_only = options.positive_scores_only.unwrap_or(true);

    let collection_join = collection_id
        .map(|_| "JOIN collection_items ci ON ci.definition_id = bd.definitionid")
        .unwrap_or("");
    let collection_note_select = collection_id
        .map(|_| ", ci.notes as collection_note")
        .unwrap_or(", NULL as collection_note");
    let collection_condition = collection_id
        .map(|id| format!("AND ci.collection_id = {}", id))
        .unwrap_or_default();

    let query = format!(
        "SELECT nlw.word, nlw.meaning, v.word as valsi, nlwbp.place{}
         FROM export_best_definitions($1, $3) bd
         JOIN valsi v ON v.valsiid = bd.valsiid
         JOIN natlangwordbestplaces nlwbp ON nlwbp.definitionid = bd.definitionid
         JOIN natlangwords nlw ON nlw.wordid = nlwbp.wordid
         {}
         WHERE v.source_langid = $2 {}
           AND (nlwbp.score > 0 OR $3 = false)
           AND EXISTS (
             SELECT 1
             FROM keywordmapping km
             WHERE km.natlangwordid = nlw.wordid AND km.definitionid = nlwbp.definitionid
           )
         ORDER BY nlw.word",
        collection_note_select, collection_join, collection_condition
    );

    let rows = transaction
        .query(&query, &[&lang_id, &source_langid, &positive_scores_only])
        .await?;
    let mut entries = String::new();

    for row in rows {
        let entry = format_natural_entry(NaturalEntry {
            word: row.get("word"),
            meaning: row.get("meaning"),
            valsi: row.get("valsi"),
            place: row.get("place"),
            collection_note: row.get("collection_note"),
        });
        entries.push_str(&entry);
    }

    Ok(entries)
}

fn format_natural_entry(entry: NaturalEntry) -> String {
    let mut result = format_natural_heading(&entry.word);
    result.push_str(&format_meaning(&entry.meaning));
    result.push_str(&format_valsi(&entry.valsi));
    result.push_str(&format_place(entry.place));
    if let Some(note) = entry.collection_note {
        if !note.is_empty() {
            result.push_str(&format_collection_note(&note));
        }
    }
    result
}

async fn generate_tsv(
    transaction: &mut Transaction<'_>,
    lang: &str,
    options: &ExportOptions,
    collection_id: Option<i32>,
    source_langid: i32,
) -> Result<String, ExportError> {
    if let Some(id) = collection_id {
        // Handle collection export
        let query = "
            SELECT
                ci.item_id, ci.definition_id, ci.notes as collection_note, ci.position,
                ci.free_content_front, ci.free_content_back, 
                ci.langid as language_id, ci.owner_user_id, ci.license,
                v.word, d.definition, d.notes as definition_notes, d.jargon, t.descriptor as word_type,
                c.rafsi, c.experimental_rafsi, c.selmaho,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_mime,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_mime
            FROM collection_items ci
            LEFT JOIN definitions d ON ci.definition_id = d.definitionid
            LEFT JOIN valsi v ON d.valsiid = v.valsiid
            LEFT JOIN valsitypes t ON v.typeid = t.typeid
            LEFT JOIN convenientdefinitions c ON c.definitionid = d.definitionid
            WHERE ci.collection_id = $1
            ORDER BY lower(COALESCE(v.word, ci.free_content_front)) NULLS LAST, ci.position, ci.item_id";

        let rows = transaction.query(query, &[&id]).await?;

        let entries: Vec<CollectionExportItem> = rows
            .into_iter()
            .map(|row| {
                let front_image_url =
                    row.get::<_, Option<Vec<u8>>>("front_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("front_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });
                let back_image_url =
                    row.get::<_, Option<Vec<u8>>>("back_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("back_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });
                CollectionExportItem::from_row(row, front_image_url, back_image_url)
            })
            .collect();
        return Ok(to_string_pretty(&entries)?);
    }

    if let Some(id) = collection_id {
        // Handle collection export
        let query = "
            SELECT
                ci.item_id, ci.definition_id, ci.notes as collection_note, ci.position,
                ci.free_content_front, ci.free_content_back,
                ci.langid as language_id, ci.owner_user_id, ci.license,
                v.word, d.definition, d.notes as definition_notes, d.jargon, t.descriptor as word_type,
                c.rafsi, c.experimental_rafsi, c.selmaho
            FROM collection_items ci
            LEFT JOIN definitions d ON ci.definition_id = d.definitionid
            LEFT JOIN valsi v ON d.valsiid = v.valsiid
            LEFT JOIN valsitypes t ON v.typeid = t.typeid
            LEFT JOIN convenientdefinitions c ON c.definitionid = d.definitionid
            WHERE ci.collection_id = $1
            ORDER BY lower(COALESCE(v.word, ci.free_content_front)) NULLS LAST, ci.position, ci.item_id";

        let rows = transaction.query(query, &[&id]).await?;
        let tsv = generate_collection_tsv(rows)?;
        return Ok(tsv);
    }

    let positive_scores_only = options.positive_scores_only.unwrap_or(true);

    let collection_join = collection_id
        .map(|_| "JOIN collection_items ci ON ci.definition_id = bd.definitionid")
        .unwrap_or("");
    let collection_note_select = collection_id
        .map(|_| ", ci.notes as collection_note")
        .unwrap_or(", NULL as collection_note");
    let collection_condition = collection_id
        .map(|id| format!("AND ci.collection_id = {}", id))
        .unwrap_or_default();

    let query = format!(
        "SELECT v.word, bd.definitionid, c.rafsi, c.experimental_rafsi, c.selmaho, c.definition,
                c.notes, d.jargon, t.descriptor{}, bd.score
         FROM export_best_definitions($1, $3) bd
         JOIN valsi v ON v.valsiid = bd.valsiid
         JOIN convenientdefinitions c ON c.definitionid = bd.definitionid
         JOIN definitions d ON d.definitionid = bd.definitionid
         JOIN valsitypes t ON t.typeid = v.typeid
         {}
         WHERE v.source_langid = $2 {}
         ORDER BY lower(v.word)",
        collection_note_select, collection_join, collection_condition
    );

    let langid = transaction
        .query_one("SELECT langid FROM languages WHERE tag = $1", &[&lang])
        .await?
        .get::<_, i32>("langid");

    let rows = transaction
        .query(&query, &[&langid, &source_langid, &positive_scores_only])
        .await?;

    // Collect all definition IDs
    let def_ids: Vec<i32> = rows
        .iter()
        .map(|row| row.get::<_, i32>("definitionid"))
        .collect();

    // Fetch gloss keywords and place keywords for all definitions
    let (gloss_map, place_map) = fetch_keywords_for_export(transaction, &def_ids).await?;

    // Determine maximum number of gloss words and place keywords
    let max_gloss_count = gloss_map.values().map(|v| v.len()).max().unwrap_or(0);
    let max_place_count = place_map.values().map(|v| v.len()).max().unwrap_or(0);

    let mut tsv = String::new();
    // Write header
    tsv.push_str("word\ttype\trafsi\texperimental_rafsi\tselmaho\tdefinition\tnotes\tjargon\tcollection_note\tscore");

    // Add gloss word columns
    for i in 1..=max_gloss_count {
        tsv.push_str(&format!("\tglossword_{}\tglossword_{}_meaning", i, i));
    }

    // Add place keyword columns
    for i in 1..=max_place_count {
        tsv.push_str(&format!("\tplacekeyword_{}\tplacekeyword_{}_meaning", i, i));
    }

    tsv.push('\n');

    for row in rows.iter() {
        let definition_id: i32 = row.get("definitionid");
        let word: String = row.get("word");
        let descriptor = export_word_type_owned(row.get("descriptor"));
        let rafsi: Option<String> = row.get("rafsi");
        let experimental_rafsi: Option<String> = row.get("experimental_rafsi");
        let selmaho: Option<String> = row.get("selmaho");
        let definition: String = row.get("definition");
        let notes: Option<String> = row.get("notes");
        let jargon: Option<String> = row.get("jargon");
        let collection_note: Option<String> = row.get("collection_note");
        let score: i64 = row.get("score");

        let gloss_keywords = gloss_map.get(&definition_id).cloned().unwrap_or_default();
        let place_keywords = place_map.get(&definition_id).cloned().unwrap_or_default();

        // Start row with basic fields
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            replace_newlines(&word),
            replace_newlines(&descriptor),
            replace_newlines(&rafsi.unwrap_or_default()),
            replace_newlines(&experimental_rafsi.unwrap_or_default()),
            replace_newlines(&selmaho.unwrap_or_default()),
            replace_newlines(&definition),
            replace_newlines(&notes.unwrap_or_default()),
            replace_newlines(&jargon.unwrap_or_default()),
            replace_newlines(&collection_note.unwrap_or_default()),
            score
        ));

        // Add gloss word columns
        for i in 0..max_gloss_count {
            if let Some(keyword) = gloss_keywords.get(i) {
                let meaning_str = keyword
                    .meaning
                    .as_ref()
                    .map(|m| replace_newlines(m))
                    .unwrap_or_default();
                tsv.push_str(&format!(
                    "\t{}\t{}",
                    replace_newlines(&keyword.word),
                    meaning_str
                ));
            } else {
                tsv.push_str("\t\t");
            }
        }

        // Add place keyword columns
        for i in 0..max_place_count {
            if let Some(keyword) = place_keywords.get(i) {
                let meaning_str = keyword
                    .meaning
                    .as_ref()
                    .map(|m| replace_newlines(m))
                    .unwrap_or_default();
                tsv.push_str(&format!(
                    "\t{}\t{}",
                    replace_newlines(&keyword.word),
                    meaning_str
                ));
            } else {
                tsv.push_str("\t\t");
            }
        }

        tsv.push('\n');
    }

    Ok(tsv)
}

fn generate_collection_tsv(rows: Vec<tokio_postgres::Row>) -> Result<String, ExportError> {
    let mut tsv = String::new();
    // Write header for collection items
    tsv.push_str("item_id\tposition\tdefinition_id\tword\tword_type\trafsi\texperimental_rafsi\tselmaho\tdefinition\tdefinition_notes\tjargon\tfree_content_front\tfree_content_back\tcollection_note\n");

    for row in rows {
        let item_id: i32 = row.get("item_id");
        let position: i32 = row.get("position");
        let definition_id: Option<i32> = row.get("definition_id");
        let word: Option<String> = row.get("word");
        let word_type = export_word_type_opt(row.get("word_type"));
        let rafsi: Option<String> = row.get("rafsi");
        let experimental_rafsi: Option<String> = row.get("experimental_rafsi");
        let selmaho: Option<String> = row.get("selmaho");
        let definition: Option<String> = row.get("definition");
        let definition_notes: Option<String> = row.get("definition_notes");
        let jargon: Option<String> = row.get("jargon");
        let free_content_front: Option<String> = row.get("free_content_front");
        let free_content_back: Option<String> = row.get("free_content_back");
        let collection_note: Option<String> = row.get("collection_note");

        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            item_id,
            position,
            definition_id.map(|id| id.to_string()).unwrap_or_default(),
            replace_newlines(&word.unwrap_or_default()),
            replace_newlines(&word_type.unwrap_or_default()),
            replace_newlines(&rafsi.unwrap_or_default()),
            replace_newlines(&experimental_rafsi.unwrap_or_default()),
            replace_newlines(&selmaho.unwrap_or_default()),
            replace_newlines(&definition.unwrap_or_default()),
            replace_newlines(&definition_notes.unwrap_or_default()),
            replace_newlines(&jargon.unwrap_or_default()),
            replace_newlines(&free_content_front.unwrap_or_default()),
            replace_newlines(&free_content_back.unwrap_or_default()),
            replace_newlines(&collection_note.unwrap_or_default())
        ));
    }
    Ok(tsv)
}

async fn generate_json(
    transaction: &mut Transaction<'_>,
    lang: &str,
    options: &ExportOptions,
    collection_id: Option<i32>,
    source_langid: i32,
) -> Result<String, ExportError> {
    if let Some(id) = collection_id {
        // Handle collection export
        let query = "
            SELECT
                ci.item_id, ci.definition_id, ci.notes as collection_note, ci.position,
                ci.free_content_front, ci.free_content_back, 
                ci.langid as language_id, ci.owner_user_id, ci.license,
                v.word, d.definition, d.notes as definition_notes, d.jargon, t.descriptor as word_type,
                c.rafsi, c.experimental_rafsi, c.selmaho,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'front') as front_image_mime,
                (SELECT img.image_data FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_data,
                (SELECT img.mime_type FROM collection_item_images cii
                    INNER JOIN collection_images img ON img.collection_image_id = cii.collection_image_id
                    WHERE cii.item_id = ci.item_id AND cii.side = 'back') as back_image_mime
            FROM collection_items ci
            LEFT JOIN definitions d ON ci.definition_id = d.definitionid
            LEFT JOIN valsi v ON d.valsiid = v.valsiid
            LEFT JOIN valsitypes t ON v.typeid = t.typeid
            LEFT JOIN convenientdefinitions c ON c.definitionid = d.definitionid
            WHERE ci.collection_id = $1
            ORDER BY ci.position";

        let rows = transaction.query(query, &[&id]).await?;

        let entries: Vec<CollectionExportItem> = rows
            .into_iter()
            .map(|row| {
                let front_image_url =
                    row.get::<_, Option<Vec<u8>>>("front_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("front_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });
                let back_image_url =
                    row.get::<_, Option<Vec<u8>>>("back_image_data")
                        .and_then(|data| {
                            row.get::<_, Option<String>>("back_image_mime")
                                .map(|mime| format!("data:{};base64,{}", mime, BASE64.encode(data)))
                        });
                CollectionExportItem::from_row(row, front_image_url, back_image_url)
            })
            .collect();
        return Ok(to_string_pretty(&entries)?);
    }

    let positive_scores_only = options.positive_scores_only.unwrap_or(true);

    let collection_join = collection_id
        .map(|_| "JOIN collection_items ci ON ci.definition_id = bd.definitionid")
        .unwrap_or("");
    let collection_note_select = collection_id
        .map(|_| ", ci.notes as collection_note")
        .unwrap_or(", NULL as collection_note");
    let collection_condition = collection_id
        .map(|id| format!("AND ci.collection_id = {}", id))
        .unwrap_or_default();

    let query = format!(
        "SELECT v.word, bd.definitionid, c.rafsi, c.experimental_rafsi, c.selmaho, c.definition,
                c.notes, d.etymology, d.jargon, t.descriptor{}, u.username, u.realname, bd.score
         FROM export_best_definitions($1, $3) bd
         JOIN valsi v ON v.valsiid = bd.valsiid
         JOIN convenientdefinitions c ON c.definitionid = bd.definitionid
         JOIN definitions d ON d.definitionid = bd.definitionid
         JOIN valsitypes t ON t.typeid = v.typeid
         LEFT JOIN users u ON u.userid = d.userid
         {}
         WHERE v.source_langid = $2 {}
         ORDER BY lower(v.word)",
        collection_note_select, collection_join, collection_condition
    );

    let langid = transaction
        .query_one("SELECT langid FROM languages WHERE tag = $1", &[&lang])
        .await?
        .get::<_, i32>("langid");

    let rows = transaction
        .query(&query, &[&langid, &source_langid, &positive_scores_only])
        .await?;

    // Collect all definition IDs
    let def_ids: Vec<i32> = rows
        .iter()
        .map(|row| row.get::<_, i32>("definitionid"))
        .collect();

    // Fetch gloss keywords and place keywords for all definitions
    let (gloss_map, place_map) = fetch_keywords_for_export(transaction, &def_ids).await?;

    let entries: Vec<DictionaryEntry> = rows
        .into_iter()
        .map(|row| {
            let definition_id: i32 = row.get("definitionid");
            DictionaryEntry {
                definition_id: Some(definition_id),
                word: row.get("word"),
                word_type: export_word_type_owned(row.get("descriptor")),
                rafsi: row.get("rafsi"),
                experimental_rafsi: row.try_get("experimental_rafsi").ok().flatten(),
                selmaho: row.get("selmaho"),
                definition: row.get("definition"),
                notes: row.get("notes"),
                etymology: row.get("etymology"),
                jargon: row.get("jargon"),
                collection_note: row.get("collection_note"),
                score: row.get::<_, i64>("score") as f32,
                gloss_keywords: gloss_map.get(&definition_id).cloned(),
                place_keywords: place_map.get(&definition_id).cloned(),
                user: row.get::<_, Option<String>>("username").map(|user| User {
                    username: user,
                    realname: row.get::<_, Option<String>>("realname"),
                }),
            }
        })
        .collect();

    Ok(to_string_pretty(&entries)?)
}

pub async fn list_cached_exports(pool: &Pool) -> Result<Vec<CachedExport>, ExportError> {
    let mut client = pool.get().await?;
    let transaction = client.transaction().await?;

    let rows = transaction
        .query(
            "SELECT cde.language_tag, cde.source_language_tag,
                l.realname AS language_realname, cde.format,
                cde.positive_scores_only, cde.filename, cde.created_at
         FROM cached_dictionary_exports cde
         JOIN languages l ON cde.language_tag = l.tag
         ORDER BY l.realname",
            &[],
        )
        .await?;

    let exports = rows
        .into_iter()
        .map(|row| CachedExport {
            language_tag: row.get("language_tag"),
            source_language_tag: row.get("source_language_tag"),
            language_realname: row.get("language_realname"),
            format: row.get("format"),
            positive_scores_only: row.get("positive_scores_only"),
            filename: row.get("filename"),
            created_at: row.get("created_at"),
        })
        .collect();

    transaction.commit().await?;
    Ok(exports)
}

pub async fn get_cached_export(
    pool: &Pool,
    language_tag: &str,
    source_language_tag: &str,
    format: &str,
    positive_scores_only: bool,
) -> Result<(Vec<u8>, String, String), ExportError> {
    let mut client = pool.get().await?;
    let transaction = client.transaction().await?;

    let row = transaction
        .query_opt(
            "SELECT content, content_type, filename
         FROM cached_dictionary_exports
         WHERE language_tag = $1
           AND source_language_tag = $2
           AND format = $3
           AND positive_scores_only = $4",
            &[
                &language_tag,
                &source_language_tag,
                &format,
                &positive_scores_only,
            ],
        )
        .await?;

    let result = match row {
        Some(row) => Ok((
            row.get("content"),
            row.get("content_type"),
            row.get("filename"),
        )),
        None => Err(ExportError::NotFound("Export not found".to_string())),
    };

    transaction.commit().await?;
    result
}

pub async fn export_all_dictionaries(pool: &Pool) -> Result<(), ExportError> {
    let client = pool.get().await?;

    let languages = client
        .query("SELECT tag FROM languages", &[])
        .await?
        .iter()
        .map(|row| row.get::<_, String>("tag"))
        .collect::<Vec<_>>();

    // Check existing cached exports (do not hold a transaction across long-running generates).
    // The background job only pre-warms the canonical Lojban-source, positive-scores-only
    // variant; other variants are generated on demand via the interactive endpoint.
    let cached_exports_rows = client
        .query(
            "SELECT language_tag, format, created_at
             FROM cached_dictionary_exports
             WHERE source_language_tag = $1 AND positive_scores_only
               AND source_revision = dictionary_export_revision(language_tag, source_language_tag)",
            &[&DEFAULT_SOURCE_LANGUAGE_TAG],
        )
        .await?;

    let mut cached_exports = std::collections::HashMap::new();
    for row in cached_exports_rows {
        let lang_tag: String = row.get("language_tag");
        let format: String = row.get("format");
        let last_export: DateTime<Utc> = row.get("created_at");
        cached_exports.insert((lang_tag, format), last_export);
    }

    drop(client);

    let canonical_options = ExportOptions {
        background: false,
        format: None,
        positive_scores_only: Some(true),
        collection_id: None,
        source_lang: Some(DEFAULT_SOURCE_LANGUAGE_TAG.to_string()),
    };

    // Publish machine-readable exports for all languages before starting the PDF work.
    for format in [
        ExportFormat::Xml,
        ExportFormat::Json,
        ExportFormat::Tsv,
        ExportFormat::LaTeX,
        ExportFormat::Pdf,
    ] {
        let format_str = format.to_string();
        for lang in &languages {
            if let Some(last_export_time) = cached_exports.get(&(lang.clone(), format_str.clone()))
            {
                let duration_since_last =
                    chrono::Utc::now().signed_duration_since(*last_export_time);
                if duration_since_last < chrono::Duration::days(1) {
                    info!(
                        "Skipping {} {} export - last cached at {}",
                        lang, format, last_export_time
                    );
                    continue;
                }
            }

            info!(
                "Exporting dictionary for language {} in format {}",
                lang, format
            );

            if let Err(error) = export_dictionary(
                pool,
                lang,
                format,
                &canonical_options,
                None,
                DEFAULT_SOURCE_LANGID,
                DEFAULT_SOURCE_LANGUAGE_TAG,
                false,
            )
            .await
            {
                error!(
                    "Failed to export {} dictionary to {}: {}",
                    lang, format, error
                );
            }
        }
    }

    Ok(())
}

fn parse_i32_csv(value: &Option<String>) -> Option<Vec<i32>> {
    let ids: Vec<i32> = value
        .as_deref()
        .unwrap_or("")
        .split(',')
        .filter_map(|s| s.trim().parse::<i32>().ok())
        .filter(|n| *n > 0)
        .collect();
    if ids.is_empty() {
        None
    } else {
        Some(ids)
    }
}

fn dictionary_entry_from_detail(d: crate::jbovlaste::DefinitionDetail) -> DictionaryEntry {
    DictionaryEntry {
        word: d.valsiword,
        word_type: export_word_type_owned(d.type_name),
        rafsi: d.official_rafsi,
        experimental_rafsi: d.experimental_rafsi,
        selmaho: d.selmaho,
        definition: d.definition,
        definition_id: Some(d.definitionid),
        notes: d.notes,
        etymology: d.etymology,
        jargon: d.jargon,
        collection_note: None,
        score: d.score,
        gloss_keywords: d.gloss_keywords,
        place_keywords: d.place_keywords,
        user: Some(User {
            username: d.username,
            realname: None,
        }),
    }
}

fn valsi_row_from_dictionary_entry(entry: &DictionaryEntry) -> ValsiRow {
    ValsiRow {
        definition_id: entry.definition_id,
        word: entry.word.clone(),
        rafsi: entry.rafsi.clone(),
        experimental_rafsi: entry.experimental_rafsi.clone(),
        selmaho: entry.selmaho.clone(),
        definition: entry.definition.clone(),
        notes: entry.notes.clone(),
        collection_note: entry.collection_note.clone(),
        descriptor: entry.word_type.clone(),
    }
}

fn format_collection_export_item(item: &CollectionExportItem, lang: &str) -> String {
    let entry = if item.definition_id.is_some() && item.word.as_ref().is_some_and(|w| !w.is_empty())
    {
        let row = ValsiRow {
            definition_id: item.definition_id,
            word: item.word.clone().unwrap_or_default(),
            rafsi: item.rafsi.clone(),
            experimental_rafsi: item.experimental_rafsi.clone(),
            selmaho: item.selmaho.clone(),
            definition: item.definition.clone().unwrap_or_default(),
            notes: item.definition_notes.clone(),
            collection_note: item.collection_note.clone(),
            descriptor: item.word_type.clone().unwrap_or_default(),
        };
        format_lojban_entry_text(&row, lang)
    } else {
        format_free_content_parts(
            item.free_content_front.as_deref().unwrap_or(""),
            item.free_content_back.as_deref().unwrap_or(""),
            item.collection_note.as_deref(),
            lang,
        )
    };
    let mut images = format!("\\collectionimages{{{}}}", item.item_id);
    if let Some(id) = item.definition_id {
        images.insert_str(0, &format!("\\definitionimages{{{id}}}"));
    }
    format_image_entry(&entry, &images, item.word.as_deref())
}

fn generate_search_export_latex(
    collection_items: &[CollectionExportItem],
    definitions: &[DictionaryEntry],
    lang: &str,
) -> String {
    let escaped_lang = escape_all(lang);
    let title = generate_title(&escaped_lang, Some(0));
    let mut body = String::new();
    if !collection_items.is_empty() {
        body.push_str("\\chapter{lo liste}");
        for item in collection_items {
            body.push_str(&format_collection_export_item(item, lang));
        }
    }
    if !definitions.is_empty() {
        body.push_str("\\chapter{lo vlaste}");
        for entry in definitions {
            body.push_str(&format_lojban_entry(
                &valsi_row_from_dictionary_entry(entry),
                lang,
            ));
        }
    }
    format!(
        "{}\n{}\n{}",
        latex_header(&title, lang),
        body,
        latex_footer()
    )
}

fn write_keyword_xml(
    writer: &mut EventWriter<Cursor<Vec<u8>>>,
    tag: &str,
    keywords: &[crate::jbovlaste::KeywordMapping],
) -> Result<(), ExportError> {
    if keywords.is_empty() {
        return Ok(());
    }
    writer.write(XmlEvent::start_element(tag))?;
    for keyword in keywords {
        writer.write(XmlEvent::start_element("keyword"))?;
        writer.write(XmlEvent::start_element("word"))?;
        writer.write(XmlEvent::Characters(&keyword.word))?;
        writer.write(XmlEvent::end_element())?;
        if let Some(meaning) = &keyword.meaning {
            writer.write(XmlEvent::start_element("meaning"))?;
            writer.write(XmlEvent::Characters(meaning))?;
            writer.write(XmlEvent::end_element())?;
        }
        writer.write(XmlEvent::end_element())?;
    }
    writer.write(XmlEvent::end_element())?;
    Ok(())
}

fn write_optional_xml(
    writer: &mut EventWriter<Cursor<Vec<u8>>>,
    tag: &str,
    value: Option<&str>,
) -> Result<(), ExportError> {
    if let Some(v) = value.filter(|s| !s.is_empty()) {
        writer.write(XmlEvent::start_element(tag))?;
        writer.write(XmlEvent::Characters(v))?;
        writer.write(XmlEvent::end_element())?;
    }
    Ok(())
}

fn generate_search_export_xml(
    collection_items: &[CollectionExportItem],
    definitions: &[DictionaryEntry],
) -> Result<String, ExportError> {
    let mut writer = EventWriter::new(Cursor::new(Vec::new()));
    writer.write(XmlEvent::StartDocument {
        version: xml::common::XmlVersion::Version10,
        encoding: Some("UTF-8"),
        standalone: None,
    })?;
    writer.write(XmlEvent::start_element("export"))?;

    writer.write(XmlEvent::start_element("collection_items"))?;
    for item in collection_items {
        writer.write(XmlEvent::start_element("item"))?;
        writer.write(XmlEvent::start_element("item_id"))?;
        writer.write(XmlEvent::Characters(&item.item_id.to_string()))?;
        writer.write(XmlEvent::end_element())?;
        writer.write(XmlEvent::start_element("position"))?;
        writer.write(XmlEvent::Characters(&item.position.to_string()))?;
        writer.write(XmlEvent::end_element())?;
        write_optional_xml(&mut writer, "word", item.word.as_deref())?;
        write_optional_xml(&mut writer, "word_type", item.word_type.as_deref())?;
        write_optional_xml(&mut writer, "rafsi", item.rafsi.as_deref())?;
        write_optional_xml(&mut writer, "selmaho", item.selmaho.as_deref())?;
        write_optional_xml(&mut writer, "definition", item.definition.as_deref())?;
        write_optional_xml(
            &mut writer,
            "definition_notes",
            item.definition_notes.as_deref(),
        )?;
        write_optional_xml(&mut writer, "jargon", item.jargon.as_deref())?;
        write_optional_xml(
            &mut writer,
            "free_content_front",
            item.free_content_front.as_deref(),
        )?;
        write_optional_xml(
            &mut writer,
            "free_content_back",
            item.free_content_back.as_deref(),
        )?;
        write_optional_xml(
            &mut writer,
            "collection_note",
            item.collection_note.as_deref(),
        )?;
        writer.write(XmlEvent::end_element())?;
    }
    writer.write(XmlEvent::end_element())?;

    writer.write(XmlEvent::start_element("definitions"))?;
    for entry in definitions {
        writer.write(XmlEvent::start_element("entry"))?;
        writer.write(XmlEvent::start_element("word"))?;
        writer.write(XmlEvent::Characters(&entry.word))?;
        writer.write(XmlEvent::end_element())?;
        writer.write(XmlEvent::start_element("type"))?;
        writer.write(XmlEvent::Characters(&entry.word_type))?;
        writer.write(XmlEvent::end_element())?;
        write_optional_xml(&mut writer, "rafsi", entry.rafsi.as_deref())?;
        write_optional_xml(&mut writer, "selmaho", entry.selmaho.as_deref())?;
        writer.write(XmlEvent::start_element("definition"))?;
        writer.write(XmlEvent::Characters(&entry.definition))?;
        writer.write(XmlEvent::end_element())?;
        write_optional_xml(&mut writer, "notes", entry.notes.as_deref())?;
        write_optional_xml(&mut writer, "etymology", entry.etymology.as_deref())?;
        write_optional_xml(&mut writer, "jargon", entry.jargon.as_deref())?;
        writer.write(XmlEvent::start_element("score"))?;
        writer.write(XmlEvent::Characters(&entry.score.to_string()))?;
        writer.write(XmlEvent::end_element())?;
        if let Some(keywords) = &entry.gloss_keywords {
            write_keyword_xml(&mut writer, "gloss_keywords", keywords)?;
        }
        if let Some(keywords) = &entry.place_keywords {
            write_keyword_xml(&mut writer, "place_keywords", keywords)?;
        }
        writer.write(XmlEvent::end_element())?;
    }
    writer.write(XmlEvent::end_element())?;
    writer.write(XmlEvent::end_element())?;

    let result = writer.into_inner().into_inner();
    String::from_utf8(result).map_err(|e| e.into())
}

fn generate_definitions_tsv(entries: &[DictionaryEntry]) -> String {
    let max_gloss_count = entries
        .iter()
        .filter_map(|e| e.gloss_keywords.as_ref().map(|v| v.len()))
        .max()
        .unwrap_or(0);
    let max_place_count = entries
        .iter()
        .filter_map(|e| e.place_keywords.as_ref().map(|v| v.len()))
        .max()
        .unwrap_or(0);

    let mut tsv = String::from(
        "word\ttype\trafsi\texperimental_rafsi\tselmaho\tdefinition\tnotes\tjargon\tcollection_note\tscore",
    );
    for i in 1..=max_gloss_count {
        tsv.push_str(&format!("\tglossword_{}\tglossword_{}_meaning", i, i));
    }
    for i in 1..=max_place_count {
        tsv.push_str(&format!("\tplacekeyword_{}\tplacekeyword_{}_meaning", i, i));
    }
    tsv.push('\n');

    for entry in entries {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            replace_newlines(&entry.word),
            replace_newlines(&entry.word_type),
            replace_newlines(entry.rafsi.as_deref().unwrap_or("")),
            replace_newlines(entry.selmaho.as_deref().unwrap_or("")),
            replace_newlines(&entry.definition),
            replace_newlines(entry.notes.as_deref().unwrap_or("")),
            replace_newlines(entry.jargon.as_deref().unwrap_or("")),
            replace_newlines(entry.collection_note.as_deref().unwrap_or("")),
            entry.score
        ));
        let gloss = entry.gloss_keywords.as_deref().unwrap_or(&[]);
        for i in 0..max_gloss_count {
            if let Some(keyword) = gloss.get(i) {
                tsv.push_str(&format!(
                    "\t{}\t{}",
                    replace_newlines(&keyword.word),
                    replace_newlines(keyword.meaning.as_deref().unwrap_or(""))
                ));
            } else {
                tsv.push_str("\t\t");
            }
        }
        let places = entry.place_keywords.as_deref().unwrap_or(&[]);
        for i in 0..max_place_count {
            if let Some(keyword) = places.get(i) {
                tsv.push_str(&format!(
                    "\t{}\t{}",
                    replace_newlines(&keyword.word),
                    replace_newlines(keyword.meaning.as_deref().unwrap_or(""))
                ));
            } else {
                tsv.push_str("\t\t");
            }
        }
        tsv.push('\n');
    }
    tsv
}

fn generate_collection_items_tsv(items: &[CollectionExportItem]) -> String {
    let mut tsv = String::from(
        "item_id\tposition\tdefinition_id\tword\tword_type\trafsi\texperimental_rafsi\tselmaho\tdefinition\tdefinition_notes\tjargon\tfree_content_front\tfree_content_back\tcollection_note\n",
    );
    for item in items {
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            item.item_id,
            item.position,
            item.definition_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            replace_newlines(item.word.as_deref().unwrap_or("")),
            replace_newlines(item.word_type.as_deref().unwrap_or("")),
            replace_newlines(item.rafsi.as_deref().unwrap_or("")),
            replace_newlines(item.selmaho.as_deref().unwrap_or("")),
            replace_newlines(item.definition.as_deref().unwrap_or("")),
            replace_newlines(item.definition_notes.as_deref().unwrap_or("")),
            replace_newlines(item.jargon.as_deref().unwrap_or("")),
            replace_newlines(item.free_content_front.as_deref().unwrap_or("")),
            replace_newlines(item.free_content_back.as_deref().unwrap_or("")),
            replace_newlines(item.collection_note.as_deref().unwrap_or(""))
        ));
    }
    tsv
}

async fn resolve_preamble_language_tag(
    pool: &Pool,
    language_ids: &Option<Vec<i32>>,
) -> Result<String, ExportError> {
    let Some(id) = language_ids.as_ref().and_then(|ids| ids.first().copied()) else {
        return Ok("en".to_string());
    };
    let client = pool.get().await?;
    match client
        .query_opt("SELECT tag FROM languages WHERE langid = $1", &[&id])
        .await?
    {
        Some(row) => Ok(row.get::<_, String>(0)),
        None => Ok("en".to_string()),
    }
}

pub async fn export_search_results(
    pool: &Pool,
    query: &SearchExportQuery,
    user_id: Option<i32>,
) -> Result<(Vec<u8>, String, String), ExportError> {
    if query.full_collection.unwrap_or(false) {
        return export_full_collection_json(pool, query, user_id).await;
    }

    if !super::models::has_search_export_constraint(query) {
        return Err(ExportError::BadRequest(
            "Add a search query or at least one filter (collection, word type, author, selmaho, source language, or search-in-phrases off).".into(),
        ));
    }

    let format = ExportFormat::from_query(query.format.as_deref())
        .map_err(|e| ExportError::BadRequest(e.to_string()))?;
    let search_term = query.search.as_deref().unwrap_or("").trim().to_string();
    let languages = parse_i32_csv(&query.languages);
    let usernames = crate::jbovlaste::dto::parse_username_list(&query.username);
    let exclude_usernames = crate::jbovlaste::dto::parse_username_list(&query.exclude_usernames);
    let selmaho = query
        .selmaho
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let word_types = crate::jbovlaste::dto::parse_word_type_list(&query.word_type);
    let mut collection_ids = query
        .collection_ids
        .as_deref()
        .map(|s| crate::collections::dto::parse_positive_id_list(s, 50))
        .unwrap_or_default();
    if query.include_popular_collections == Some(true) {
        let popular = crate::collections::service::query_popular_learnt_collection_ids(pool)
            .await
            .map_err(boxed)?;
        collection_ids = crate::collections::service::merge_collection_ids(collection_ids, popular);
    }

    let use_semantic = query.semantic.unwrap_or(false)
        && !search_term.is_empty()
        && crate::search_helpers::valsi_regex_pattern(&search_term).is_none();
    let collection_only = query.collection_only.unwrap_or(false);
    // Authors∪collections: collection matches ∪ author-scoped dictionary.
    // Skip dictionary for collection-only export, or when collections are set without authors.
    let has_collections = !collection_ids.is_empty();
    let has_authors = usernames.is_some();
    let skip_dictionary_fallback = collection_only || (has_collections && !has_authors);
    let collection_item_usernames = if collection_only {
        usernames.clone()
    } else {
        None
    };

    if use_semantic {
        if crate::utils::embeddings::embeddings_disabled() {
            return Err(ExportError::BadRequest(
                "Semantic search is disabled. Use text search instead.".into(),
            ));
        }
        let embedding = crate::utils::embeddings::get_embedding(&search_term)
            .await
            .map_err(boxed)?;
        let semantic_embedding = Some(pgvector::Vector::from(embedding.clone()));

        let collection_fut = async {
            if collection_ids.is_empty() {
                return Ok((Vec::new(), 0_i64));
            }
            let filters = crate::collections::dto::ListCollectionItemsFilters {
                languages: languages.clone(),
                selmaho: selmaho.clone(),
                word_type: word_types.clone(),
                usernames: collection_item_usernames.clone(),
                exclude_usernames: exclude_usernames.clone(),
                source_langid: query.source_langid,
                search_in_phrases: query.search_in_phrases,
                semantic_embedding: semantic_embedding.clone(),
                match_item_id: None,
                dedupe_by_content: false,
            };
            crate::collections::service::search_items_in_collections_for_export(
                pool,
                collection_ids.clone(),
                Some(search_term.clone()),
                filters,
                SEARCH_EXPORT_ROW_CAP,
            )
            .await
            .map_err(|e| -> AppError { e.to_string().into() })
        };

        if skip_dictionary_fallback {
            let (collection_items, collection_total) = collection_fut.await?;
            return finalize_search_export(
                pool,
                format,
                collection_items,
                collection_total,
                Vec::new(),
                0,
                &languages,
            )
            .await;
        }

        let params = crate::jbovlaste::SearchDefinitionsParams {
            page: 1,
            per_page: SEARCH_EXPORT_ROW_CAP,
            search_term: search_term.clone(),
            include_comments: false,
            sort_by: "word".to_string(),
            sort_order: "asc".to_string(),
            languages: languages.clone(),
            selmaho: selmaho.clone(),
            usernames: usernames.clone(),
            exclude_usernames: exclude_usernames.clone(),
            word_type: word_types.clone(),
            source_langid: query.source_langid,
            search_in_phrases: query.search_in_phrases,
            include_total_count: true,
            exclude_definition_id: None,
        };

        let (collection_result, defs_result) = tokio::join!(
            collection_fut,
            crate::jbovlaste::service::semantic_search(pool, params, embedding, None)
        );
        let (collection_items, collection_total) = collection_result?;
        let defs = defs_result.map_err(|e| e.detail())?;
        return finalize_search_export(
            pool,
            format,
            collection_items,
            collection_total,
            defs.definitions
                .into_iter()
                .map(dictionary_entry_from_detail)
                .collect(),
            defs.total,
            &languages,
        )
        .await;
    }

    let collection_fut = async {
        if collection_ids.is_empty() {
            return Ok((Vec::new(), 0_i64));
        }
        let filters = crate::collections::dto::ListCollectionItemsFilters {
            languages: languages.clone(),
            selmaho: selmaho.clone(),
            word_type: word_types.clone(),
            usernames: collection_item_usernames.clone(),
            exclude_usernames: exclude_usernames.clone(),
            source_langid: query.source_langid,
            search_in_phrases: query.search_in_phrases,
            semantic_embedding: None,
            match_item_id: None,
            dedupe_by_content: false,
        };
        crate::collections::service::search_items_in_collections_for_export(
            pool,
            collection_ids,
            if search_term.is_empty() {
                None
            } else {
                Some(search_term.clone())
            },
            filters,
            SEARCH_EXPORT_ROW_CAP,
        )
        .await
        .map_err(|e| -> AppError { e.to_string().into() })
    };

    if skip_dictionary_fallback {
        let (collection_items, collection_total) = collection_fut.await?;
        return finalize_search_export(
            pool,
            format,
            collection_items,
            collection_total,
            Vec::new(),
            0,
            &languages,
        )
        .await;
    }

    let params = crate::jbovlaste::SearchDefinitionsParams {
        page: 1,
        per_page: SEARCH_EXPORT_ROW_CAP,
        search_term: search_term.clone(),
        include_comments: false,
        sort_by: "word".to_string(),
        sort_order: "asc".to_string(),
        languages: languages.clone(),
        selmaho: selmaho.clone(),
        usernames: usernames.clone(),
        exclude_usernames: exclude_usernames.clone(),
        word_type: word_types.clone(),
        source_langid: query.source_langid,
        search_in_phrases: query.search_in_phrases,
        include_total_count: true,
        exclude_definition_id: None,
    };

    let (collection_result, defs_result) = tokio::join!(
        collection_fut,
        crate::jbovlaste::service::search_definitions(pool, params, None)
    );
    let (collection_items, collection_total) = collection_result?;
    let defs = defs_result.map_err(|e| e.detail())?;
    finalize_search_export(
        pool,
        format,
        collection_items,
        collection_total,
        defs.definitions
            .into_iter()
            .map(dictionary_entry_from_detail)
            .collect(),
        defs.total,
        &languages,
    )
    .await
}

async fn finalize_search_export(
    pool: &Pool,
    format: ExportFormat,
    collection_items: Vec<CollectionExportItem>,
    collection_total: i64,
    definitions: Vec<DictionaryEntry>,
    definition_total: i64,
    languages: &Option<Vec<i32>>,
) -> Result<(Vec<u8>, String, String), ExportError> {
    let combined = collection_total.saturating_add(definition_total);
    if combined > SEARCH_EXPORT_ROW_CAP {
        return Err(ExportError::BadRequest(format!(
            "Too many matching rows ({}). Narrow the search (limit is {}).",
            combined, SEARCH_EXPORT_ROW_CAP
        )));
    }
    if collection_items.is_empty() && definitions.is_empty() {
        return Err(ExportError::BadRequest(
            "No matching definitions or collection items to export.".into(),
        ));
    }

    let lang = resolve_preamble_language_tag(pool, languages).await?;
    let filename = format!("search-export.{}", format.file_extension());
    let content_type = format.content_type().to_string();

    let content = match format {
        ExportFormat::Pdf => {
            let latex = generate_search_export_latex(&collection_items, &definitions, &lang);
            let mut client = pool.get().await.map_err(boxed)?;
            let transaction = client.transaction().await.map_err(boxed)?;
            let allowed_item_ids: Vec<i32> =
                collection_items.iter().map(|item| item.item_id).collect();
            let images = load_pdf_images(&transaction, &latex, &allowed_item_ids).await?;
            transaction.commit().await.map_err(boxed)?;
            generate_pdf(latex, images).await?
        }
        ExportFormat::LaTeX => {
            generate_search_export_latex(&collection_items, &definitions, &lang).into_bytes()
        }
        ExportFormat::Xml => {
            generate_search_export_xml(&collection_items, &definitions)?.into_bytes()
        }
        ExportFormat::Json => to_vec_pretty(&SearchExportJson {
            collection_items,
            definitions,
        })
        .map_err(boxed)?,
        ExportFormat::Tsv => {
            let mut files: Vec<(String, String)> = Vec::new();
            if !collection_items.is_empty() {
                files.push((
                    "collection-items.tsv".to_string(),
                    generate_collection_items_tsv(&collection_items),
                ));
            }
            if !definitions.is_empty() {
                files.push((
                    "definitions.tsv".to_string(),
                    generate_definitions_tsv(&definitions),
                ));
            }
            let refs: Vec<(&str, &str)> = files
                .iter()
                .map(|(n, c)| (n.as_str(), c.as_str()))
                .collect();
            zip_tsv_files(&refs)?
        }
    };

    Ok((content, content_type, filename))
}

fn collection_export_filename(name: &str) -> String {
    let sanitized: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let base = if sanitized.is_empty() {
        "collection".to_string()
    } else {
        sanitized
    };
    format!("{base}-export.json")
}

async fn export_full_collection_json(
    pool: &Pool,
    query: &SearchExportQuery,
    user_id: Option<i32>,
) -> Result<(Vec<u8>, String, String), ExportError> {
    let format = ExportFormat::from_query(query.format.as_deref())
        .map_err(|e| ExportError::BadRequest(e.to_string()))?;
    if format != ExportFormat::Json {
        return Err(ExportError::BadRequest(
            "Full collection export supports JSON format only.".to_string(),
        ));
    }

    let collection_ids = query
        .collection_ids
        .as_deref()
        .map(|s| crate::collections::dto::parse_positive_id_list(s, 50))
        .unwrap_or_default();
    let [collection_id] = collection_ids.as_slice() else {
        return Err(ExportError::BadRequest(
            "Full collection export requires exactly one collection id.".to_string(),
        ));
    };

    let export = crate::collections::service::export_collection_full(pool, *collection_id, user_id)
        .await
        .map_err(|e| match e {
            crate::error::AppError::Auth(_) => ExportError::AccessDenied,
            crate::error::AppError::NotFound(_) => ExportError::NotFound(e.to_string()),
            other => ExportError::from(other.to_string()),
        })?;

    let filename = collection_export_filename(&export.collection.name);
    let content = to_vec_pretty(&export).map_err(boxed)?;
    Ok((
        content,
        ExportFormat::Json.content_type().to_string(),
        filename,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::latex::escape_tex;

    #[test]
    fn pdf_images_include_each_attachment_at_every_matching_entry() {
        let directory = tempdir().unwrap();
        let mut png = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(1200, 40)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let images = vec![
            PdfExportImage {
                marker: "\\definitionimages{7}".into(),
                data: png.get_ref().clone(),
            },
            PdfExportImage {
                marker: "\\definitionimages{7}".into(),
                data: png.into_inner(),
            },
        ];
        let latex =
            "First\\definitionimages{7}\nSecond\\definitionimages{7}\nOther\\definitionimages{9}";
        assert_eq!(pdf_image_ids(latex, "definitionimages"), vec![7, 9]);
        let output = materialize_pdf_images(latex, &images, directory.path()).unwrap();
        assert_eq!(output.matches("\\includegraphics[").count(), 4);
        assert!(!output.contains("\\definitionimages{7}"));
        assert!(!output.contains("\\definitionimages{9}"));
        for filename in ["export-image-0.png", "export-image-1.png"] {
            assert!(directory.path().join(filename).exists());
        }
    }

    #[test]
    fn pdf_images_decode_webp_uploads() {
        let directory = tempdir().unwrap();
        let mut webp = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(40, 1200)
            .write_to(&mut webp, image::ImageFormat::WebP)
            .unwrap();
        materialize_pdf_images(
            "\\collectionimages{3}",
            &[PdfExportImage {
                marker: "\\collectionimages{3}".into(),
                data: webp.into_inner(),
            }],
            directory.path(),
        )
        .unwrap();
        let image = image::open(directory.path().join("export-image-0.png")).unwrap();
        assert_eq!((image.width(), image.height()), (40, 1200));
    }

    #[test]
    fn pdf_images_remove_unillustrated_markers_in_large_dictionaries() {
        let directory = tempdir().unwrap();
        let mut latex = String::new();
        for id in 1..=20_000 {
            latex.push_str(&format!("Entry {id}\\definitionimages{{{id}}}\n"));
        }
        latex.push_str(
            "\\definitionimages{invalid}\\collectionimages{3}\\definitionimages{unfinished",
        );
        let output = materialize_pdf_images(&latex, &[], directory.path()).unwrap();
        assert!(output.starts_with("Entry 1\nEntry 2\n"));
        assert!(output.contains("Entry 20000\n"));
        assert!(!output.contains("\\collectionimages{3}"));
        assert!(output.ends_with("\\definitionimages{invalid}\\definitionimages{unfinished"));
    }

    #[test]
    fn dictionary_and_collection_entries_reference_their_own_images() {
        let row = ValsiRow {
            definition_id: Some(42),
            word: "pixra".into(),
            rafsi: None,
            experimental_rafsi: None,
            selmaho: None,
            definition: "a picture".into(),
            notes: None,
            collection_note: None,
            descriptor: "gismu".into(),
        };
        assert!(format_lojban_entry(&row, "en").contains("\\exportentry{\\definitionimages{42}}"));
        let item: CollectionExportItem = serde_json::from_str(
            r#"{"item_id":17,"position":0,"definition_id":42,"word":"pixra","definition":"a picture"}"#,
        )
        .unwrap();
        let latex = generate_search_export_latex(&[item], &[], "en");
        assert_eq!(pdf_image_ids(&latex, "definitionimages"), vec![42]);
        assert_eq!(pdf_image_ids(&latex, "collectionimages"), vec![17]);
    }

    #[test]
    fn pdf_pictures_use_the_whole_column_in_every_language() {
        let directory = tempdir().unwrap();
        let mut png = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(100, 100)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let images =
            [r"\definitionimages{42}", r"\collectionimages{17}"].map(|marker| PdfExportImage {
                marker: marker.into(),
                data: png.get_ref().clone(),
            });
        let item = CollectionExportItem {
            item_id: 17,
            definition_id: Some(42),
            word: Some("pixra".into()),
            definition_notes: Some("caption".into()),
            ..Default::default()
        };
        for lang in ["en", "art-picture"] {
            let latex = format_collection_export_item(&item, lang);
            let output = materialize_pdf_images(&latex, &images, directory.path()).unwrap();
            assert!(output.contains("caption"));
            assert_eq!(
                output
                    .matches(
                        r"\includegraphics[width=\linewidth,height=\textheight,keepaspectratio]"
                    )
                    .count(),
                2
            );
        }
    }

    #[test]
    fn rafsi_export_keeps_proposals_labeled() {
        let row = ValsiRow {
            definition_id: None,
            word: "ckeji".into(),
            rafsi: Some("kej".into()),
            experimental_rafsi: Some("kex".into()),
            selmaho: None,
            definition: "ashamed".into(),
            notes: None,
            collection_note: None,
            descriptor: "gismu".into(),
        };
        let text = format_lojban_entry(&row, "en");
        assert!(text.contains("[kej]"));
        assert!(text.contains("Experimental rafsi: kex"));
    }

    #[test]
    fn export_filename_includes_source_language_tag() {
        assert_eq!(
            build_export_filename(None, "jbo", "hi", "json"),
            "dictionary-jbo-hi.json"
        );
    }

    #[test]
    fn export_filename_for_collection_uses_target_language_only() {
        assert_eq!(
            build_export_filename(Some(42), "jbo", "hi", "zip"),
            "collection-42-hi.zip"
        );
    }

    #[test]
    fn export_filename_defaults_to_lojban_source_tag() {
        // This is the canonical cache key the background builder pre-warms.
        assert_eq!(
            build_export_filename(None, DEFAULT_SOURCE_LANGUAGE_TAG, "hi", "json"),
            "dictionary-jbo-hi.json"
        );
    }

    #[test]
    fn search_export_constraint_requires_query_or_filter() {
        use super::super::models::{has_search_export_constraint, SearchExportQuery};
        assert!(!has_search_export_constraint(&SearchExportQuery::default()));
        assert!(has_search_export_constraint(&SearchExportQuery {
            search: Some("broda".into()),
            ..Default::default()
        }));
        assert!(has_search_export_constraint(&SearchExportQuery {
            word_type: Some("1".into()),
            ..Default::default()
        }));
        assert!(has_search_export_constraint(&SearchExportQuery {
            collection_ids: Some("12,15".into()),
            ..Default::default()
        }));
        assert!(!has_search_export_constraint(&SearchExportQuery {
            languages: Some("2".into()),
            ..Default::default()
        }));
        assert!(has_search_export_constraint(&SearchExportQuery {
            search_in_phrases: Some(false),
            ..Default::default()
        }));
        assert!(has_search_export_constraint(&SearchExportQuery {
            full_collection: Some(true),
            collection_ids: Some("42".into()),
            ..Default::default()
        }));
        assert!(!has_search_export_constraint(&SearchExportQuery {
            full_collection: Some(true),
            collection_ids: Some("1,2".into()),
            ..Default::default()
        }));
    }

    #[test]
    fn export_format_from_query_accepts_aliases() {
        assert_eq!(
            ExportFormat::from_query(Some("tex")).unwrap(),
            ExportFormat::LaTeX
        );
        assert!(ExportFormat::from_query(Some("docx")).is_err());
        assert_eq!(
            format!("search-export.{}", ExportFormat::Json.file_extension()),
            "search-export.json"
        );
        assert_eq!(
            format!("search-export.{}", ExportFormat::Tsv.file_extension()),
            "search-export.zip"
        );
    }

    #[test]
    fn curly_links_render_as_italic_without_braces() {
        let out = format_export_text("See also {klama}", false, true);
        assert!(
            out.contains(
                "\\textit{k\\allowbreak{}l\\allowbreak{}a\\allowbreak{}m\\allowbreak{}a\\allowbreak{}}",
            ),
            "expected italic curly link, got: {out}"
        );
        assert!(
            !out.contains("\\{klama\\}"),
            "braces should be removed: {out}"
        );
        assert!(out.starts_with("See also "), "prefix preserved: {out}");
    }

    #[test]
    fn curly_links_skip_numeric_inners_like_ui() {
        let out = format_export_text("index {1} and {broda}", false, true);
        assert!(
            out.contains("\\{1\\}"),
            "numeric braces stay literal under full escape: {out}"
        );
        assert!(
            out.contains(
                "\\textit{b\\allowbreak{}r\\allowbreak{}o\\allowbreak{}d\\allowbreak{}a\\allowbreak{}}",
            ),
            "broda link present: {out}"
        );
    }

    #[test]
    fn curly_links_do_not_touch_math_braces() {
        let out = format_export_text("See also {klama} and $x_{1}$", false, false);
        assert!(out.contains("$x_{1}$"), "math preserved: {out}");
        assert!(out.contains("\\textit{"), "link still italic: {out}");
    }

    #[test]
    fn literal_math_characters_do_not_break_pdf_exports() {
        let out = format_export_text("via $x_2$ and \"x_3$, considers today", false, false);
        assert!(out.contains("$x_2$"));
        assert!(out.contains("\"x\\_3\\$, considers today"));
        let out = format_export_text("cost $5 and bare x_1", false, false);
        assert!(out.contains("\\$5"));
        assert!(out.contains("x\\_1"));
        let math = r"$F(A) = \operatorname{img}_f(A)$";
        assert_eq!(format_export_text(math, false, false), math);
    }

    #[test]
    fn nested_json_and_unmatched_braces_remain_valid_latex() {
        let out = format_export_text(
            "JSON: {\"outer\":{\"inner\":4}}. See {klama}.",
            false,
            false,
        );
        assert!(out.contains("\\}. See \\textit{"));
        assert!(escape_tex("unclosed { and stray }", false).contains("unclosed \\{ and stray \\}"));
        assert_eq!(
            escape_tex("<\\>", false),
            "\\textless{}\\textbackslash{}\\textgreater{}"
        );
    }

    #[test]
    fn long_headwords_get_allowbreak() {
        let word = "verylongvalsiword";
        let out = breakable_escape_all(word);
        assert!(
            out.contains("\\allowbreak{}"),
            "expected terminated allowbreak in {out}"
        );
        assert!(
            !out.contains("\\allowbreakl") && !out.contains("\\allowbreakv"),
            "bare allowbreak must not glue to next letter: {out}"
        );
        assert_eq!(
            out.matches("\\allowbreak{}").count(),
            word.chars().count(),
            "one break opportunity per character"
        );
    }

    #[test]
    fn notes_format_uses_italic_curly_links() {
        let notes = Some("See also {klama}.".to_string());
        let out = format_notes(&notes);
        assert!(
            out.contains("\\textit{"),
            "notes should italicize links: {out}"
        );
        assert!(!out.contains("\\{klama\\}"), "no literal braces: {out}");
    }
}

#[cfg(test)]
mod positive_scores_integration {
    use super::*;
    use std::collections::HashMap;

    async fn export_fixture(prefix: &str) -> (Pool, String, i32, i32) {
        let url = crate::test_db_guard::disposable_database_url("EXPORT_TEST_DATABASE_URL");
        let manager = deadpool_postgres::Manager::new(url.parse().unwrap(), tokio_postgres::NoTls);
        let pool = Pool::builder(manager).build().unwrap();
        let client = pool.get().await.unwrap();
        let suffix = std::process::id();
        let tag = format!("{prefix}-{suffix}");
        let langid: i32 = client
            .query_one(
                "INSERT INTO languages (tag, englishname, lojbanname, realname)
                 VALUES ($1, 'Export test language', 'Export test language', 'Export test language')
                 RETURNING langid",
                &[&tag],
            )
            .await
            .unwrap()
            .get(0);
        let userid: i32 = client
            .query_one(
                "INSERT INTO users (username, password, email, created_at, role)
                 VALUES ($1, 'unused', $2, NOW(), 'user') RETURNING userid",
                &[&tag, &format!("{tag}@example.invalid")],
            )
            .await
            .unwrap()
            .get(0);
        let valsiid: i32 = client
            .query_one(
                "INSERT INTO valsi (word, typeid, userid, time)
                 VALUES ($1, 1, $2, 0) RETURNING valsiid",
                &[&tag, &userid],
            )
            .await
            .unwrap()
            .get(0);
        let definitionid: i32 = client
            .query_one(
                "INSERT INTO definitions (langid, valsiid, definitionnum, definition, userid, time)
                 VALUES ($1, $2, 1, 'original export text', $3, 0) RETURNING definitionid",
                &[&langid, &valsiid, &userid],
            )
            .await
            .unwrap()
            .get(0);
        (pool, tag, definitionid, valsiid)
    }

    #[tokio::test]
    #[ignore = "requires EXPORT_TEST_DATABASE_URL with the migrated disposable schema"]
    async fn keeps_last_dictionary_export_until_replacement_is_ready() {
        let (pool, tag, definitionid, valsiid) = export_fixture("export-test").await;
        let client = pool.get().await.unwrap();
        let options = ExportOptions {
            positive_scores_only: Some(false),
            ..Default::default()
        };
        let generate = || {
            export_dictionary(
                &pool,
                &tag,
                ExportFormat::Xml,
                &options,
                None,
                1,
                "jbo",
                true,
            )
        };
        let download = || get_cached_export(&pool, &tag, "jbo", "xml", false);

        let (original, _, _) = generate().await.unwrap();
        assert!(String::from_utf8_lossy(&original).contains("original export text"));
        client
            .execute(
                "UPDATE definitions SET definition = 'replacement export text'
                 WHERE definitionid = $1",
                &[&definitionid],
            )
            .await
            .unwrap();
        assert_eq!(download().await.unwrap().0, original);

        let (replacement, _, _) = generate().await.unwrap();
        assert!(String::from_utf8_lossy(&replacement).contains("replacement export text"));
        assert_eq!(download().await.unwrap().0, replacement);

        client
            .execute(
                "UPDATE cached_dictionary_exports SET created_at = NOW() - INTERVAL '5 days'
                 WHERE language_tag = $1",
                &[&tag],
            )
            .await
            .unwrap();
        let cached = list_cached_exports(&pool).await.unwrap();
        assert!(cached.iter().any(|entry| entry.language_tag == tag));
        assert_eq!(download().await.unwrap().0, replacement);

        // An official headword change also invalidates exports through the all-language rafsi trigger.
        let renamed = format!("{tag}-renamed");
        client
            .execute(
                "UPDATE valsi SET word = $1 WHERE valsiid = $2",
                &[&renamed, &valsiid],
            )
            .await
            .unwrap();
        assert_eq!(download().await.unwrap().0, replacement);
        let (updated, _, _) = generate().await.unwrap();
        assert!(String::from_utf8_lossy(&updated).contains(&renamed));
        assert_eq!(download().await.unwrap().0, updated);
    }

    fn parse_entries(bytes: &[u8]) -> Vec<serde_json::Value> {
        serde_json::from_slice(bytes).unwrap()
    }

    #[tokio::test]
    #[ignore = "requires EXPORT_TEST_DATABASE_URL with the migrated disposable schema"]
    async fn false_exports_nonpositive_definitions_even_when_word_has_positive() {
        let (pool, tag, definitionid, _) = export_fixture("mixed-score-test").await;
        let client = pool.get().await.unwrap();
        client
            .execute(
                "INSERT INTO definitionvotes (valsiid, langid, definitionid, value, userid, time)
             SELECT valsiid, langid, definitionid, 1, userid, 0
             FROM definitions WHERE definitionid = $1",
                &[&definitionid],
            )
            .await
            .unwrap();
        client
            .execute(
                "INSERT INTO definitions (langid, valsiid, definitionnum, definition, userid, time)
             SELECT langid, valsiid, 2, 'unrated definition', userid, 0
             FROM definitions WHERE definitionid = $1",
                &[&definitionid],
            )
            .await
            .unwrap();
        drop(client);

        let true_opts = ExportOptions {
            background: false,
            format: Some("json".into()),
            positive_scores_only: Some(true),
            source_lang: Some("jbo".into()),
            collection_id: None,
        };
        let false_opts = ExportOptions {
            background: false,
            format: Some("json".into()),
            positive_scores_only: Some(false),
            source_lang: Some("jbo".into()),
            collection_id: None,
        };

        let (true_bytes, _, _) = export_dictionary(
            &pool,
            &tag,
            ExportFormat::Json,
            &true_opts,
            None,
            1,
            "jbo",
            true,
        )
        .await
        .expect("true export");
        let true_entries = parse_entries(&true_bytes);
        assert!(
            true_entries
                .iter()
                .all(|e| e["score"].as_f64().unwrap_or(0.0) > 0.0),
            "positive-only export must not include nonpositive scores"
        );

        let (false_bytes, _, _) = export_dictionary(
            &pool,
            &tag,
            ExportFormat::Json,
            &false_opts,
            None,
            1,
            "jbo",
            true,
        )
        .await
        .expect("false export");
        let false_entries = parse_entries(&false_bytes);
        let false_nonpos = false_entries
            .iter()
            .filter(|e| e["score"].as_f64().unwrap_or(1.0) <= 0.0)
            .count();
        assert!(
            false_nonpos > 0,
            "positive_scores_only=false must include nonpositive definitions"
        );
        assert!(
            false_entries.len() > true_entries.len(),
            "unfiltered export should be larger than positive-only"
        );

        // Root-cause regression: a word with both positive and nonpositive definitions
        // must contribute the nonpositive row(s) when the filter is disabled.
        let mut by_word: HashMap<String, Vec<f64>> = HashMap::new();
        for e in &false_entries {
            let word = e["word"].as_str().unwrap_or("").to_string();
            let score = e["score"].as_f64().unwrap_or(0.0);
            by_word.entry(word).or_default().push(score);
        }
        let has_mixed_word = by_word
            .values()
            .any(|scores| scores.iter().any(|s| *s > 0.0) && scores.iter().any(|s| *s <= 0.0));
        assert!(
            has_mixed_word,
            "expected at least one word to export both positive and nonpositive definitions when filter is off"
        );
    }
}
