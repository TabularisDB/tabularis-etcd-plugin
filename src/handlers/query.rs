use super::metadata::COLUMNS;
use crate::{
    client::{self, MAX_RESULT},
    error::{RpcError, TOO_LARGE},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use etcd_client::{GetOptions, SortOrder, SortTarget};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    hash::{BuildHasher, RandomState},
    sync::Mutex,
    time::{Duration, Instant},
};

const MAX_KEY: usize = 16 * 1024;
const MAX_PAGE: u32 = 500;
const MAX_CURSORS: usize = 64;
const EXPIRED: RpcError = RpcError(-32000, "No matching next page; restart at page 1");
const SYNTAX: RpcError = RpcError(
    -32602,
    "Expected GET or PREFIX followed by one nonempty JSON string",
);

struct Read {
    key: Vec<u8>,
    prefix: bool,
    browse_limit: Option<u32>,
}

fn parse(params: &Value, scope: &[u8]) -> Result<Read, RpcError> {
    let text = params["query"].as_str().ok_or(SYNTAX)?.trim();
    let (key, prefix, browse_limit) =
        if let Some(rest) = text.strip_prefix("SELECT * FROM \"keys\"") {
            let limit = if rest.is_empty() {
                None
            } else {
                let digits = rest.strip_prefix(" LIMIT ").ok_or(SYNTAX)?;
                if !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(SYNTAX);
                }
                Some(
                    digits
                        .parse::<u32>()
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or(SYNTAX)?,
                )
            };
            if scope.is_empty() {
                return Err(RpcError(
                    -32602,
                    "Configure a browse prefix or run an explicit PREFIX query",
                ));
            }
            (scope.to_vec(), true, limit)
        } else {
            let (cmd, literal) = text.split_once(char::is_whitespace).ok_or(SYNTAX)?;
            let prefix = match cmd {
                "GET" => false,
                "PREFIX" => true,
                _ => return Err(SYNTAX),
            };
            let key: String = serde_json::from_str(literal.trim()).map_err(|_| SYNTAX)?;
            (key.into_bytes(), prefix, None)
        };
    if key.is_empty() || key.len() > MAX_KEY {
        return Err(SYNTAX);
    }
    if !key.starts_with(scope) {
        return Err(RpcError(-32000, "Key outside configured prefix"));
    }
    Ok(Read {
        key,
        prefix,
        browse_limit,
    })
}

// etcd's exclusive upper bound; a single NUL as range_end means unbounded.
fn prefix_end(key: &[u8]) -> Vec<u8> {
    let Some(i) = key.iter().rposition(|b| *b != 255) else {
        return vec![0];
    };
    let mut end = key[..=i].to_vec();
    end[i] += 1;
    end
}

fn cell(bytes: &[u8]) -> Value {
    match std::str::from_utf8(bytes) {
        Ok(text) => Value::String(text.to_owned()),
        Err(_) => json!({"encoding":"base64", "data":STANDARD.encode(bytes)}),
    }
}

struct Cursor {
    prefix: Vec<u8>,
    limit: u32,
    page: u32,
    revision: i64,
    cluster: u64,
    start: Vec<u8>,
}

struct Search {
    started: Instant,
    next: Option<Cursor>,
}

#[derive(Default)]
struct State {
    scope: Vec<u8>,
    searches: HashMap<u64, Search>,
}

#[derive(Default)]
pub struct Queries {
    // Avoid retaining connection parameters (notably passwords) in cursor state.
    hasher: RandomState,
    state: Mutex<State>,
}

fn number(value: &Value, default: u32) -> Result<u32, RpcError> {
    if value.is_null() {
        return Ok(default);
    }
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
        .ok_or(RpcError(-32602, "Expected a positive page and limit"))
}

impl Queries {
    pub fn initialize(&self, params: &Value) -> Result<Value, RpcError> {
        let scope = match &params["settings"]["prefix"] {
            Value::Null => Vec::new(),
            Value::String(s) if s.len() <= MAX_KEY => s.as_bytes().to_vec(),
            _ => return Err(RpcError(-32602, "Invalid browse prefix")),
        };
        *self.state.lock().unwrap() = State {
            scope,
            ..State::default()
        };
        Ok(Value::Null)
    }

    pub fn classify(&self, params: &Value) -> Value {
        let valid = parse(params, &self.state.lock().unwrap().scope).is_ok();
        json!({"kind": if valid {"select"} else {"unknown"}})
    }

    fn begin(
        &self,
        params: &Value,
        page: u32,
        id: u64,
        started: Instant,
    ) -> Result<(Read, u32, Option<Cursor>), RpcError> {
        let mut state = self.state.lock().unwrap();
        let read = parse(params, &state.scope)?;
        let limit = number(&params["limit"], 100)?
            .min(MAX_PAGE)
            .min(read.browse_limit.unwrap_or(MAX_PAGE));
        let searches = &mut state.searches;
        searches.retain(|_, s| s.started.elapsed() < Duration::from_secs(120));
        // Consume before awaiting: cancellation, errors and compaction all invalidate it.
        let previous = searches.remove(&id).and_then(|s| s.next);
        let cursor = if page == 1 {
            None
        } else {
            Some(
                previous
                    .filter(|c| {
                        read.prefix && c.prefix == read.key && c.limit == limit && c.page == page
                    })
                    .ok_or(EXPIRED)?,
            )
        };
        if read.prefix {
            if searches.len() >= MAX_CURSORS {
                let oldest = *searches.iter().min_by_key(|(_, s)| s.started).unwrap().0;
                searches.remove(&oldest);
            }
            searches.insert(
                id,
                Search {
                    started,
                    next: None,
                },
            );
        }
        Ok((read, limit, cursor))
    }

    pub async fn execute(&self, params: &Value) -> Result<Value, RpcError> {
        let page = number(&params["page"], 1)?;
        let connection = &params["params"];
        let id = self.hasher.hash_one((connection, &params["session_id"]));
        let started = Instant::now();
        let (read, limit, cursor) = self.begin(params, page, id, started)?;
        let mut options = GetOptions::new().with_limit(if read.prefix { limit.into() } else { 1 });
        if read.prefix {
            options = options
                .with_range(prefix_end(&read.key))
                .with_sort(SortTarget::Key, SortOrder::Ascend);
        }
        let start = if let Some(c) = &cursor {
            options = options.with_revision(c.revision);
            c.start.clone()
        } else {
            read.key.clone()
        };
        let response = client::range(connection, start.clone(), options).await?;
        let invalid = || RpcError(-32000, "Invalid etcd range response");
        let header = response.header().ok_or_else(invalid)?;
        let revision = cursor.as_ref().map_or(header.revision(), |c| c.revision);
        if revision <= 0
            || cursor
                .as_ref()
                .is_some_and(|c| c.cluster != header.cluster_id())
            || response.kvs().len() > limit as usize
            || (!read.prefix && response.kvs().len() > 1)
        {
            return Err(invalid());
        }
        let rows = encode_rows(&response, &read, &start)?;
        if response.more() {
            if !read.prefix {
                return Err(invalid());
            }
            let mut start = response.kvs().last().ok_or_else(invalid)?.key().to_vec();
            start.push(0);
            let mut state = self.state.lock().unwrap();
            // A newer search or reinitialization may have superseded this request.
            let search = state
                .searches
                .get_mut(&id)
                .filter(|s| s.started == started)
                .ok_or(EXPIRED)?;
            search.next = Some(Cursor {
                prefix: read.key,
                limit,
                page: page.checked_add(1).ok_or(EXPIRED)?,
                revision,
                cluster: header.cluster_id(),
                start,
            });
        }
        let mut result = json!({"columns":COLUMNS, "affected_rows":0, "truncated":response.more(),
            "pagination":{"page":page,"page_size":limit,"has_more":response.more(),"total_rows":null}});
        result["rows"] = Value::Array(rows);
        Ok(result)
    }
}

fn encode_rows(
    response: &etcd_client::GetResponse,
    read: &Read,
    start: &[u8],
) -> Result<Vec<Value>, RpcError> {
    let mut rows = Vec::new();
    let mut size = 512;
    let mut last = None;
    for kv in response.kvs() {
        let key = kv.key();
        if key < start
            || last.is_some_and(|k| key <= k)
            || !key.starts_with(&read.key)
            || (!read.prefix && key != read.key)
        {
            return Err(RpcError(-32000, "Invalid etcd range response"));
        }
        if key.len() > MAX_KEY || size + key.len() + kv.value().len() > MAX_RESULT {
            return Err(TOO_LARGE);
        }
        let row = json!([
            cell(key),
            cell(kv.value()),
            kv.create_revision().to_string(),
            kv.mod_revision().to_string(),
            kv.version().to_string(),
            kv.lease().to_string()
        ]);
        size += serde_json::to_vec(&row).unwrap().len() + 1;
        if size > MAX_RESULT {
            return Err(TOO_LARGE);
        }
        rows.push(row);
        last = Some(key);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_ranges_and_binary_cells() {
        assert_eq!(prefix_end(b"/demo/"), b"/demo0");
        assert_eq!(prefix_end(b"a\xff"), b"b");
        assert_eq!(prefix_end(b"\xff"), [0]);
        assert_eq!(cell(b""), "");
        assert_eq!(
            cell(b"\0\xff\x01"),
            json!({"encoding":"base64","data":"AP8B"})
        );
        assert_eq!(cell(b"AP8B"), "AP8B");
    }
}
