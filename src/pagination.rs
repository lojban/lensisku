/// Upper bound for `per_page`/`limit` on list endpoints, so one request cannot ask for
/// an unbounded result set.
pub const MAX_PER_PAGE: i64 = 100;

/// Normalize optional page query values into `(page, per_page, offset)`.
pub fn page_window(
    page: Option<i64>,
    per_page: Option<i64>,
    default_per_page: i64,
    max_per_page: i64,
) -> (i64, i64, i64) {
    let page = page.unwrap_or(1).max(1);
    let per_page = per_page.unwrap_or(default_per_page).clamp(1, max_per_page);
    let offset = page.saturating_sub(1).saturating_mul(per_page);
    (page, per_page, offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_history_normalizes_extreme_page_numbers() {
        assert_eq!(
            page_window(Some(i64::MAX), Some(i64::MAX), 20, MAX_PER_PAGE),
            (i64::MAX, MAX_PER_PAGE, i64::MAX)
        );
        assert_eq!(
            page_window(Some(i64::MIN), Some(-1), 20, MAX_PER_PAGE),
            (1, 1, 0)
        );
    }
}
