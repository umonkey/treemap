use crate::types::{Error, Result};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct PaginationQuery {
    pub cursor: Option<String>,
    pub limit: Option<u64>,
}

impl PaginationQuery {
    pub fn clamped_limit(&self, default: u64, max: u64) -> u64 {
        self.limit.unwrap_or(default).clamp(1, max)
    }
}

pub fn parse_u64_cursor(raw: Option<&str>) -> Result<Option<u64>> {
    let Some(value) = raw else {
        return Ok(None);
    };

    let parsed = value
        .parse::<u64>()
        .map_err(|_| Error::BadRequestMessage(format!("Malformed cursor: {value}")))?;

    Ok(Some(parsed))
}

pub fn parse_pair_cursor(raw: Option<&str>) -> Result<Option<(u64, u64)>> {
    let Some(value) = raw else {
        return Ok(None);
    };

    let (first, second) = value
        .split_once(':')
        .ok_or_else(|| Error::BadRequestMessage(format!("Malformed cursor: {value}")))?;

    let first = first
        .parse::<u64>()
        .map_err(|_| Error::BadRequestMessage(format!("Malformed cursor: {value}")))?;
    let second = second
        .parse::<u64>()
        .map_err(|_| Error::BadRequestMessage(format!("Malformed cursor: {value}")))?;

    Ok(Some((first, second)))
}

pub fn take_page_with_has_more<T>(items: &mut Vec<T>, limit: u64) -> bool {
    if let Ok(limit) = usize::try_from(limit) {
        if items.len() > limit {
            items.truncate(limit);
            return true;
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamped_limit() {
        let default = PaginationQuery::default();
        assert_eq!(default.clamped_limit(50, 100), 50);

        let zero = PaginationQuery {
            cursor: None,
            limit: Some(0),
        };
        assert_eq!(zero.clamped_limit(50, 100), 1);

        let over = PaginationQuery {
            cursor: None,
            limit: Some(500),
        };
        assert_eq!(over.clamped_limit(50, 100), 100);

        let within = PaginationQuery {
            cursor: None,
            limit: Some(25),
        };
        assert_eq!(within.clamped_limit(50, 100), 25);
    }

    #[test]
    fn test_parse_u64_cursor() {
        assert_eq!(parse_u64_cursor(None).unwrap(), None);
        assert_eq!(parse_u64_cursor(Some("0")).unwrap(), Some(0));
        assert_eq!(parse_u64_cursor(Some("42")).unwrap(), Some(42));

        for invalid in ["", "-1", "abc", "1:2"] {
            assert!(
                matches!(
                    parse_u64_cursor(Some(invalid)),
                    Err(Error::BadRequestMessage(_))
                ),
                "Cursor {invalid:?} should be rejected"
            );
        }
    }

    #[test]
    fn test_parse_pair_cursor() {
        assert_eq!(parse_pair_cursor(None).unwrap(), None);
        assert_eq!(
            parse_pair_cursor(Some("1700000000:42")).unwrap(),
            Some((1700000000, 42))
        );

        for invalid in ["", "10", "a:1", "1:b", "1:2:3", ":1", "1:"] {
            assert!(
                matches!(
                    parse_pair_cursor(Some(invalid)),
                    Err(Error::BadRequestMessage(_))
                ),
                "Cursor {invalid:?} should be rejected"
            );
        }
    }

    #[test]
    fn test_take_page_with_has_more() {
        let mut exact = vec![1, 2, 3];
        assert!(!take_page_with_has_more(&mut exact, 3));
        assert_eq!(exact, vec![1, 2, 3]);

        let mut more = vec![1, 2, 3, 4];
        assert!(take_page_with_has_more(&mut more, 3));
        assert_eq!(more, vec![1, 2, 3]);

        let mut fewer = vec![1, 2];
        assert!(!take_page_with_has_more(&mut fewer, 3));
        assert_eq!(fewer, vec![1, 2]);
    }
}
