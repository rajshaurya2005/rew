use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OracleClass {
    AuthzIdor,
    AuthnAdmin,
    Injection,
    Static,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TokenSource {
    JsonPointer { pointer: String },
    SetCookie { cookie_name: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthInjection {
    BearerHeader,
    Header { name: String },
    Cookie { name: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct HttpRequestSpec {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub query: BTreeMap<String, String>,
    #[serde(default)]
    pub body: Option<serde_json::Value>,
    #[serde(default)]
    pub auth_profile: Option<String>,
    #[serde(default)]
    pub follow_redirects: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AuthProfile {
    pub name: String,
    pub login_request: HttpRequestSpec,
    pub token_source: TokenSource,
    pub inject_as: AuthInjection,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Assertion {
    StatusIn {
        codes: Vec<u16>,
    },
    JsonSubset {
        #[serde(default)]
        path: Option<String>,
        expected: serde_json::Value,
    },
    RequiredKeys {
        #[serde(default)]
        path: Option<String>,
        keys: Vec<String>,
    },
    ForbiddenKeys {
        #[serde(default)]
        path: Option<String>,
        keys: Vec<String>,
    },
    BodyMatches {
        pattern: String,
    },
    BodyNotMatches {
        pattern: String,
    },
    HeaderMatches {
        name: String,
        pattern: String,
    },
    HeaderAbsent {
        name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OracleCase {
    pub name: String,
    pub request: HttpRequestSpec,
    #[serde(default)]
    pub assertions: Vec<Assertion>,
    #[serde(default)]
    pub mutating: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct OracleSpec {
    pub id: String,
    pub version: u32,
    pub class: OracleClass,
    pub title: String,
    #[serde(default)]
    pub cwe: Option<String>,
    #[serde(default)]
    pub route: Option<String>,
    #[serde(default)]
    pub auth_profiles: BTreeMap<String, AuthProfile>,
    #[serde(default)]
    pub exploit_cases: Vec<OracleCase>,
    #[serde(default)]
    pub normal_cases: Vec<OracleCase>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub max_body_bytes: Option<usize>,
}

impl OracleSpec {
    pub fn from_yaml_str(raw: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(raw)
    }

    pub fn to_yaml_string(&self) -> Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ProbeRequest {
    pub method: String,
    pub path: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub query: BTreeMap<String, String>,
    #[serde(default)]
    pub body: Option<serde_json::Value>,
    #[serde(default)]
    pub auth_profile: Option<AuthProfile>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub max_body_bytes: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProbeResponse {
    pub status: u16,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    pub body: String,
    pub truncated: bool,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CaseResult {
    pub name: String,
    pub is_exploit: bool,
    pub passed: bool,
    #[serde(default)]
    pub status: Option<u16>,
    #[serde(default)]
    pub failures: Vec<String>,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OracleResult {
    pub spec_id: String,
    pub class: OracleClass,
    pub passed: bool,
    pub exploit_passed: bool,
    pub normal_passed: bool,
    #[serde(default)]
    pub cases: Vec<CaseResult>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SpecValidationError {
    #[error("required field '{0}' is empty")]
    EmptyField(String),
    #[error("oracle class requires at least one {0} case")]
    MissingCases(String),
    #[error("non-symbolic credential or secret at '{location}': {detail}")]
    NonSymbolicValue { location: String, detail: String },
    #[error("case '{case_name}' references unknown auth profile '{profile}'")]
    UnknownAuthProfile { case_name: String, profile: String },
    #[error("invalid oracle spec: {0}")]
    InvalidSpec(String),
}

const SENSITIVE_SUBSTRINGS: &[&str] = &[
    "password",
    "passwd",
    "passphrase",
    "secret",
    "token",
    "api_key",
    "apikey",
    "api-key",
    "authorization",
    "cookie",
    "email",
    "credential",
    "private_key",
    "private-key",
];

const SENSITIVE_TOKENS: &[&str] = &["pass", "pwd"];

fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    if SENSITIVE_SUBSTRINGS.iter().any(|k| lower.contains(k)) {
        return true;
    }
    lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|part| SENSITIVE_TOKENS.contains(&part))
}

fn is_valid_var_name(name: &str) -> bool {
    !name.is_empty()
        && name.bytes().any(|b| b.is_ascii_alphanumeric())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn is_valid_placeholder_token(token: &str) -> bool {
    if let Some(rest) = token.strip_prefix("$REW_") {
        return is_valid_var_name(rest);
    }
    if let Some(rest) = token
        .strip_prefix("${REW_")
        .and_then(|s| s.strip_suffix('}'))
    {
        return is_valid_var_name(rest);
    }
    false
}

fn is_valid_key_token(token: &str) -> bool {
    !token.is_empty()
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn is_valid_scheme_token(token: &str) -> bool {
    !token.is_empty()
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn is_key_placeholder_pair(segment: &str) -> bool {
    let Some((key, val)) = segment.split_once('=') else {
        return false;
    };
    is_valid_key_token(key) && is_valid_placeholder_token(val)
}

fn is_symbolic_placeholder(val: &str) -> bool {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return false;
    }
    if trimmed.contains(';') {
        return trimmed
            .split(';')
            .all(|part| is_key_placeholder_pair(part.trim()));
    }
    if is_valid_placeholder_token(trimmed) || is_key_placeholder_pair(trimmed) {
        return true;
    }
    let Some((scheme, rest)) = trimmed.split_once(' ') else {
        return false;
    };
    is_valid_scheme_token(scheme) && is_valid_placeholder_token(rest)
}

fn check_string_map(
    entries: &BTreeMap<String, String>,
    location: &str,
    section: &str,
    label: &str,
    errors: &mut Vec<SpecValidationError>,
) {
    for (k, v) in entries {
        if is_sensitive_key(k) && !is_symbolic_placeholder(v) {
            errors.push(SpecValidationError::NonSymbolicValue {
                location: format!("{location}.{section}.{k}"),
                detail: format!("sensitive {label} must reference $REW_* placeholder"),
            });
        }
    }
}

fn check_json_value(
    value: &serde_json::Value,
    location: &str,
    parent_sensitive: bool,
    errors: &mut Vec<SpecValidationError>,
) {
    match value {
        serde_json::Value::String(s) => {
            if parent_sensitive && !is_symbolic_placeholder(s) {
                errors.push(SpecValidationError::NonSymbolicValue {
                    location: location.to_owned(),
                    detail: "sensitive field must reference $REW_* placeholder".to_owned(),
                });
            }
        }
        serde_json::Value::Array(items) => {
            for (idx, item) in items.iter().enumerate() {
                check_json_value(
                    item,
                    &format!("{location}[{idx}]"),
                    parent_sensitive,
                    errors,
                );
            }
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                check_json_value(v, &format!("{location}.{k}"), is_sensitive_key(k), errors);
            }
        }
        _ => {}
    }
}

fn check_request(req: &HttpRequestSpec, location: &str, errors: &mut Vec<SpecValidationError>) {
    if req.method.trim().is_empty() {
        errors.push(SpecValidationError::EmptyField(format!(
            "{location}.method"
        )));
    }
    if req.path.trim().is_empty() {
        errors.push(SpecValidationError::EmptyField(format!("{location}.path")));
    }
    check_string_map(&req.headers, location, "headers", "header", errors);
    check_string_map(&req.query, location, "query", "query parameter", errors);
    if let Some(body) = &req.body {
        check_json_value(body, &format!("{location}.body"), false, errors);
    }
}

fn check_cases(
    cases: &[OracleCase],
    profiles: &BTreeMap<String, AuthProfile>,
    prefix: &str,
    errors: &mut Vec<SpecValidationError>,
) {
    for case in cases {
        let loc = format!("{prefix}.{}", case.name);
        if case.name.trim().is_empty() {
            errors.push(SpecValidationError::EmptyField(format!("{prefix}.name")));
        }
        if case.assertions.is_empty() {
            errors.push(SpecValidationError::EmptyField(format!("{loc}.assertions")));
        }
        if let Some(profile) = &case.request.auth_profile
            && !profiles.contains_key(profile)
        {
            errors.push(SpecValidationError::UnknownAuthProfile {
                case_name: case.name.clone(),
                profile: profile.clone(),
            });
        }
        check_request(&case.request, &loc, errors);
    }
}

pub fn validate_symbolic_spec(spec: &OracleSpec) -> Result<(), Vec<SpecValidationError>> {
    let mut errors = Vec::new();
    if spec.id.trim().is_empty() {
        errors.push(SpecValidationError::EmptyField("id".to_owned()));
    }
    if spec.title.trim().is_empty() {
        errors.push(SpecValidationError::EmptyField("title".to_owned()));
    }
    if spec.class == OracleClass::Static {
        if spec.exploit_cases.is_empty() && spec.normal_cases.is_empty() {
            errors.push(SpecValidationError::MissingCases(
                "exploit or normal".to_owned(),
            ));
        }
    } else {
        if spec.exploit_cases.is_empty() {
            errors.push(SpecValidationError::MissingCases("exploit".to_owned()));
        }
        if spec.normal_cases.is_empty() {
            errors.push(SpecValidationError::MissingCases("normal".to_owned()));
        }
    }
    for (name, profile) in &spec.auth_profiles {
        check_request(
            &profile.login_request,
            &format!("auth_profiles.{name}.login_request"),
            &mut errors,
        );
    }
    check_cases(
        &spec.exploit_cases,
        &spec.auth_profiles,
        "exploit_cases",
        &mut errors,
    );
    check_cases(
        &spec.normal_cases,
        &spec.auth_profiles,
        "normal_cases",
        &mut errors,
    );
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{
        Assertion, AuthInjection, AuthProfile, HttpRequestSpec, OracleCase, OracleClass,
        OracleSpec, SpecValidationError, TokenSource, validate_symbolic_spec,
    };

    fn get_case(name: &str, path: &str, codes: Vec<u16>) -> OracleCase {
        OracleCase {
            name: name.to_owned(),
            request: HttpRequestSpec {
                method: "GET".to_owned(),
                path: path.to_owned(),
                headers: BTreeMap::new(),
                query: BTreeMap::new(),
                body: None,
                auth_profile: Some("user_a".to_owned()),
                follow_redirects: Some(false),
            },
            assertions: vec![Assertion::StatusIn { codes }],
            mutating: false,
        }
    }

    fn has_non_symbolic(errs: &[SpecValidationError], suffix: &str) -> bool {
        errs.iter().any(|e| {
            matches!(
                e,
                SpecValidationError::NonSymbolicValue { location, .. }
                    if location.ends_with(suffix)
            )
        })
    }

    fn sample_spec(password_value: &str) -> OracleSpec {
        let login = AuthProfile {
            name: "user_a".to_owned(),
            login_request: HttpRequestSpec {
                method: "POST".to_owned(),
                path: "/api/login".to_owned(),
                headers: BTreeMap::new(),
                query: BTreeMap::new(),
                body: Some(serde_json::json!({
                    "email": "$REW_USER_A_EMAIL",
                    "password": password_value
                })),
                auth_profile: None,
                follow_redirects: None,
            },
            token_source: TokenSource::JsonPointer {
                pointer: "/token".to_owned(),
            },
            inject_as: AuthInjection::BearerHeader,
        };
        OracleSpec {
            id: "idor-notes".to_owned(),
            version: 1,
            class: OracleClass::AuthzIdor,
            title: "IDOR on notes endpoint".to_owned(),
            cwe: Some("CWE-639".to_owned()),
            route: Some("/api/notes/:id".to_owned()),
            auth_profiles: BTreeMap::from([("user_a".to_owned(), login)]),
            exploit_cases: vec![get_case(
                "user_a_reads_user_b",
                "/api/notes/2",
                vec![401, 403, 404],
            )],
            normal_cases: vec![get_case("user_a_reads_own", "/api/notes/1", vec![200])],
            timeout_ms: Some(5000),
            max_body_bytes: Some(65536),
        }
    }

    #[test]
    fn symbolic_spec_passes_validation_and_roundtrips() {
        let spec = sample_spec("$REW_USER_A_PASSWORD");
        assert!(validate_symbolic_spec(&spec).is_ok());
        let yaml = spec.to_yaml_string().unwrap();
        assert_eq!(spec, OracleSpec::from_yaml_str(&yaml).unwrap());
    }

    #[test]
    fn literal_password_fails_symbolic_validation() {
        let errs = validate_symbolic_spec(&sample_spec("hardcoded_secret_123")).unwrap_err();
        assert!(has_non_symbolic(&errs, "password"));
    }

    #[test]
    fn literal_secret_in_query_fails_validation() {
        let mut spec = sample_spec("$REW_USER_A_PASSWORD");
        spec.exploit_cases[0]
            .request
            .query
            .insert("api_key".to_owned(), "sk_live_literal".to_owned());
        let errs = validate_symbolic_spec(&spec).unwrap_err();
        assert!(has_non_symbolic(&errs, ".query.api_key"));
    }

    #[test]
    fn literal_secret_in_json_array_fails_validation() {
        let mut spec = sample_spec("$REW_USER_A_PASSWORD");
        spec.exploit_cases[0].request.body = Some(serde_json::json!([
            {"password": "literal_in_array"},
            {"tokens": ["literal_token_item"]}
        ]));
        let errs = validate_symbolic_spec(&spec).unwrap_err();
        assert!(has_non_symbolic(&errs, "body[0].password"));
        assert!(has_non_symbolic(&errs, "body[1].tokens[0]"));
    }

    #[test]
    fn empty_assertions_fails_validation() {
        let mut spec = sample_spec("$REW_USER_A_PASSWORD");
        spec.exploit_cases[0].assertions.clear();
        let errs = validate_symbolic_spec(&spec).unwrap_err();
        assert!(errs.iter().any(|e| matches!(
            e,
            SpecValidationError::EmptyField(f) if f.ends_with(".assertions")
        )));
    }

    #[test]
    fn empty_static_spec_fails_validation() {
        let mut spec = sample_spec("$REW_USER_A_PASSWORD");
        spec.class = OracleClass::Static;
        spec.exploit_cases.clear();
        spec.normal_cases.clear();
        let errs = validate_symbolic_spec(&spec).unwrap_err();
        assert!(
            errs.iter()
                .any(|e| matches!(e, SpecValidationError::MissingCases(_)))
        );
    }

    #[test]
    fn placeholder_and_key_matching_handles_edge_cases() {
        let mut valid = sample_spec("$REW_USER_A_PASSWORD");
        let req = &mut valid.exploit_cases[0].request;
        req.headers
            .insert("Authorization".to_owned(), "Bearer $REW_TOKEN".to_owned());
        req.headers
            .insert("Cookie".to_owned(), "session=$REW_COOKIE".to_owned());
        req.query.insert("bypass".to_owned(), "true".to_owned());
        req.query
            .insert("passport".to_owned(), "AB123456".to_owned());
        assert!(validate_symbolic_spec(&valid).is_ok());

        for bad in [
            "$REW_",
            "${REW_}",
            "$REW_TOKEN leaked",
            "Bearer $REW_TOKEN extra",
        ] {
            let mut spec = sample_spec(bad);
            spec.exploit_cases[0]
                .request
                .headers
                .insert("Authorization".to_owned(), bad.to_owned());
            assert!(validate_symbolic_spec(&spec).is_err());
        }
    }
}
