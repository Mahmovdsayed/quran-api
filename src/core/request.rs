use crate::core::error::ApiError;
use std::collections::BTreeMap;

pub type QueryParams = BTreeMap<String, String>;

pub fn build_query_string(params: &QueryParams) -> String {
    if params.is_empty() {
        return String::new();
    }
    let encoded: Vec<String> = params
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value)
            )
        })
        .collect();
    if encoded.is_empty() {
        String::new()
    } else {
        format!("?{}", encoded.join("&"))
    }
}

pub fn filter_query(params: &QueryParams, allowed: &[&str]) -> QueryParams {
    params
        .iter()
        .filter(|(key, value)| allowed.contains(&key.as_str()) && !value.trim().is_empty())
        .map(|(key, value)| (key.clone(), value.trim().to_owned()))
        .collect()
}

pub fn filter_query_with_prefixes(
    params: &QueryParams,
    allowed: &[&str],
    allowed_prefixes: &[&str],
) -> QueryParams {
    params
        .iter()
        .filter(|(key, value)| {
            !value.trim().is_empty()
                && (allowed.contains(&key.as_str())
                    || allowed_prefixes
                        .iter()
                        .any(|prefix| key.starts_with(prefix)))
        })
        .map(|(key, value)| (key.clone(), value.trim().to_owned()))
        .collect()
}

pub fn required<'a>(query: &'a QueryParams, key: &str) -> Result<&'a str, ApiError> {
    query
        .get(key)
        .map(String::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ApiError::BadRequest(format!("Missing required query parameter: {key}")))
}

pub fn parse_u32(query: &QueryParams, key: &str) -> Result<u32, ApiError> {
    required(query, key)?.parse::<u32>().map_err(|_| {
        ApiError::BadRequest(format!(
            "Query parameter '{key}' must be a positive integer"
        ))
    })
}

pub fn validate_range(name: &str, value: u32, min: u32, max: u32) -> Result<u32, ApiError> {
    if value < min || value > max {
        return Err(ApiError::BadRequest(format!(
            "{name} must be between {min} and {max}"
        )));
    }
    Ok(value)
}

pub fn validate_positive(name: &str, value: u32) -> Result<u32, ApiError> {
    if value == 0 {
        return Err(ApiError::BadRequest(format!(
            "{name} must be a positive integer"
        )));
    }
    Ok(value)
}

pub fn validate_chapter_number(value: u32) -> Result<u32, ApiError> {
    validate_range("chapter_number", value, 1, 114)
}

pub fn validate_page_number(value: u32) -> Result<u32, ApiError> {
    validate_range("page_number", value, 1, 604)
}

pub fn validate_juz_number(value: u32) -> Result<u32, ApiError> {
    validate_range("juz_number", value, 1, 30)
}

pub fn validate_hizb_number(value: u32) -> Result<u32, ApiError> {
    validate_range("hizb_number", value, 1, 60)
}

pub fn validate_rub_el_hizb_number(value: u32) -> Result<u32, ApiError> {
    validate_range("rub_el_hizb_number", value, 1, 240)
}

pub fn validate_ruku_number(value: u32) -> Result<u32, ApiError> {
    validate_range("ruku_number", value, 1, 558)
}

pub fn validate_manzil_number(value: u32) -> Result<u32, ApiError> {
    validate_range("manzil_number", value, 1, 7)
}

pub fn validate_verse_key(key: &str) -> Result<(), ApiError> {
    let mut parts = key.split(':');
    let chapter = parts.next().and_then(|v| v.parse::<u32>().ok());
    let verse = parts.next().and_then(|v| v.parse::<u32>().ok());
    if parts.next().is_some() {
        return Err(ApiError::BadRequest(
            "verse_key must use the format chapter:verse (for example 1:1)".into(),
        ));
    }
    match (chapter, verse) {
        (Some(c), Some(v)) if (1..=114).contains(&c) && v >= 1 => Ok(()),
        _ => Err(ApiError::BadRequest(
            "verse_key must use the format chapter:verse with chapter 1..=114 and verse >= 1"
                .into(),
        )),
    }
}

pub fn validate_pagination(params: &QueryParams, max_per_page: u32) -> Result<(), ApiError> {
    if let Some(page) = params.get("page") {
        let value = page.parse::<u32>().map_err(|_| {
            ApiError::BadRequest("Query parameter 'page' must be a positive integer".into())
        })?;
        validate_positive("page", value)?;
    }
    if let Some(per_page) = params.get("per_page") {
        let value = per_page.parse::<u32>().map_err(|_| {
            ApiError::BadRequest("Query parameter 'per_page' must be a positive integer".into())
        })?;
        validate_range("per_page", value, 1, max_per_page)?;
    }
    if let Some(limit) = params.get("limit") {
        let value = limit.parse::<u32>().map_err(|_| {
            ApiError::BadRequest("Query parameter 'limit' must be a positive integer".into())
        })?;
        validate_range("limit", value, 1, max_per_page)?;
    }
    if let Some(size) = params.get("size") {
        let value = size.parse::<u32>().map_err(|_| {
            ApiError::BadRequest("Query parameter 'size' must be a positive integer".into())
        })?;
        validate_range("size", value, 1, max_per_page)?;
    }
    Ok(())
}

pub fn validate_language(params: &QueryParams) -> Result<(), ApiError> {
    if let Some(language) = params.get("language") {
        let valid = !language.is_empty()
            && language.len() <= 16
            && language
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(ApiError::BadRequest(
                "Query parameter 'language' must be a valid language code".into(),
            ));
        }
    }
    Ok(())
}

pub fn validate_timestamp_ms(query: &QueryParams, key: &str) -> Result<u64, ApiError> {
    required(query, key)?.parse::<u64>().map_err(|_| {
        ApiError::BadRequest(format!(
            "Query parameter '{key}' must be a non-negative integer"
        ))
    })
}

pub fn validate_id_string(name: &str, value: &str) -> Result<(), ApiError> {
    let valid = !value.trim().is_empty()
        && value.len() <= 64
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ':');
    if !valid {
        return Err(ApiError::BadRequest(format!("Invalid {name}")));
    }
    Ok(())
}
