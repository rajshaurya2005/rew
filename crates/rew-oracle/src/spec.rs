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

const SENSITIVE_KEYS: &[&str] = &[
    "password",
    "passwd",
    "pass",
    "secret",
    "token",
    "api_key",
    "apikey",
    "authorization",
    "cookie",
    "x-api-key",
    "email",
    "credential",
    "private_key",
];

fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    SENSITIVE_KEYS.iter().any(|k| lower.contains(k))
}

fn is_symbolic_placeholder(val: &str) -> bool {
    let trimmed = val.trim();
    trimmed.contains("$REW_") || trimmed.contains("${REW_")
}

fn check_headers(
    headers: &BTreeMap<String, String>,
    location: &str,
    errors: &mut Vec<SpecValidationError>,
) {
    for (k, v) in headers {
        if is_sensitive_key(k) && !is_symbolic_placeholder(v) {
            errors.push(SpecValidationError::NonSymbolicValue {
                location: format!("{location}.headers.{k}"),
                detail: "sensitive header must reference $REW_* placeholder".to_owned(),
            });
        }
    }
}

fn check_json_value(
    value: &serde_json::Value,
    location: &str,
    errors: &mut Vec<SpecValidationError>,
) {
    let Some(map) = value.as_object() else {
        return;
    };
    for (k, v) in map {
        let child_loc = format!("{location}.{k}");
        if let Some(s) = v.as_str() {
            if is_sensitive_key(k) && !is_symbolic_placeholder(s) {
                errors.push(SpecValidationError::NonSymbolicValue {
                    location: child_loc,
                    detail: "sensitive field must reference $REW_* placeholder".to_owned(),
                });
            }
        } else {
            check_json_value(v, &child_loc, errors);
        }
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
    check_headers(&req.headers, location, errors);
    if let Some(body) = &req.body {
        check_json_value(body, &format!("{location}.body"), errors);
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
    if spec.class != OracleClass::Static && spec.exploit_cases.is_empty() {
        errors.push(SpecValidationError::MissingCases("exploit".to_owned()));
    }
    if spec.class != OracleClass::Static && spec.normal_cases.is_empty() {
        errors.push(SpecValidationError::MissingCases("normal".to_owned()));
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

    fn sample_spec(password_value: &str) -> OracleSpec {
        let mut profiles = BTreeMap::new();
        profiles.insert(
            "user_a".to_owned(),
            AuthProfile {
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
            },
        );
        OracleSpec {
            id: "idor-notes".to_owned(),
            version: 1,
            class: OracleClass::AuthzIdor,
            title: "IDOR on notes endpoint".to_owned(),
            cwe: Some("CWE-639".to_owned()),
            route: Some("/api/notes/:id".to_owned()),
            auth_profiles: profiles,
            exploit_cases: vec![OracleCase {
                name: "user_a_reads_user_b".to_owned(),
                request: HttpRequestSpec {
                    method: "GET".to_owned(),
                    path: "/api/notes/2".to_owned(),
                    headers: BTreeMap::new(),
                    query: BTreeMap::new(),
                    body: None,
                    auth_profile: Some("user_a".to_owned()),
                    follow_redirects: Some(false),
                },
                assertions: vec![Assertion::StatusIn {
                    codes: vec![401, 403, 404],
                }],
                mutating: false,
            }],
            normal_cases: vec![OracleCase {
                name: "user_a_reads_own".to_owned(),
                request: HttpRequestSpec {
                    method: "GET".to_owned(),
                    path: "/api/notes/1".to_owned(),
                    headers: BTreeMap::new(),
                    query: BTreeMap::new(),
                    body: None,
                    auth_profile: Some("user_a".to_owned()),
                    follow_redirects: Some(false),
                },
                assertions: vec![Assertion::StatusIn { codes: vec![200] }],
                mutating: false,
            }],
            timeout_ms: Some(5000),
            max_body_bytes: Some(65536),
        }
    }

    #[test]
    fn symbolic_spec_passes_validation_and_roundtrips() {
        let spec = sample_spec("$REW_USER_A_PASSWORD");
        assert!(validate_symbolic_spec(&spec).is_ok());
        let yaml = spec.to_yaml_string().unwrap();
        let parsed = OracleSpec::from_yaml_str(&yaml).unwrap();
        assert_eq!(spec, parsed);
    }

    #[test]
    fn literal_password_fails_symbolic_validation() {
        let spec = sample_spec("hardcoded_secret_123");
        let errs = validate_symbolic_spec(&spec).unwrap_err();
        assert!(errs.iter().any(|e| matches!(
            e,
            SpecValidationError::NonSymbolicValue { location, .. }
                if location.ends_with("password")
        )));
    }
}
