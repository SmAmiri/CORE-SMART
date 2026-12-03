//! Kernel tests: OpenAI-compatible provider, keychain secrets and secret-free settings.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::sync::{Arc, Mutex};

use coresmart_core::ai::{
    CompletionRequest, KeychainStore, Message, OpenAiCompatibleProvider, Provider, SecretStore,
    Transport,
};
use coresmart_core::settings::{
    load, save, settings_path, ProviderKind, ProviderSettings, Settings, SETTINGS_FILE,
};
use coresmart_core::Error;
use tempfile::tempdir;

const SECRET: &str = "sk-test-only-not-real";
const MODEL: &str = "gpt-test-model";
const LABEL: &str = "coresmart-openai-test";

#[derive(Default)]
struct FakeSecrets(Mutex<HashMap<String, String>>);

impl SecretStore for FakeSecrets {
    fn get(&self, label: &str) -> Result<Option<String>, Error> {
        Ok(self.0.lock().unwrap().get(label).cloned())
    }

    fn set(&self, label: &str, value: &str) -> Result<(), Error> {
        self.0
            .lock()
            .unwrap()
            .insert(label.to_string(), value.to_string());
        Ok(())
    }

    fn delete(&self, label: &str) -> Result<(), Error> {
        self.0.lock().unwrap().remove(label);
        Ok(())
    }
}

#[derive(Default)]
struct Record {
    calls: usize,
    url: String,
    bearer: String,
    body: Vec<u8>,
}

struct FakeTransport {
    record: Arc<Mutex<Record>>,
    response: String,
}

impl Transport for FakeTransport {
    fn post_json(&self, url: &str, bearer: &str, body: &[u8]) -> Result<String, Error> {
        let mut record = self.record.lock().unwrap();
        record.calls += 1;
        record.url = url.to_string();
        record.bearer = bearer.to_string();
        record.body = body.to_vec();
        Ok(self.response.clone())
    }
}

fn settings() -> Settings {
    Settings {
        provider: ProviderSettings {
            kind: ProviderKind::OpenAiCompatible,
            base_url: "https://api.example.test/v1".to_string(),
            model: MODEL.to_string(),
            secret_label: LABEL.to_string(),
        },
    }
}

fn response() -> String {
    format!(
        "{{\"model\":\"{MODEL}\",\"choices\":[{{\"message\":{{\"content\":\"drafted text\"}}}}]}}"
    )
}

#[test]
fn settings_path_points_into_the_data_directory() {
    let dir = tempdir().unwrap();
    assert_eq!(settings_path(dir.path()), dir.path().join(SETTINGS_FILE));
}

#[test]
fn saving_settings_creates_only_settings_toml_without_credentials() {
    let dir = tempdir().unwrap();

    save(dir.path(), &settings()).unwrap();

    let entries: Vec<OsString> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(entries, vec![OsString::from(SETTINGS_FILE)]);
    let text = fs::read_to_string(dir.path().join(SETTINGS_FILE)).unwrap();
    assert!(text.contains(MODEL));
    assert!(!text.contains(SECRET));
    assert!(!text.contains("api_key"));
    assert!(!text.contains("token"));
}

#[test]
fn loading_missing_settings_creates_no_file() {
    let dir = tempdir().unwrap();

    assert!(load(dir.path()).unwrap().is_none());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn settings_roundtrip_preserves_provider_configuration() {
    let dir = tempdir().unwrap();
    let original = settings();

    save(dir.path(), &original).unwrap();

    assert_eq!(load(dir.path()).unwrap(), Some(original));
}

#[test]
fn invalid_settings_are_rejected_before_writing() {
    let dir = tempdir().unwrap();
    let mut bad = settings();
    bad.provider.model = String::new();

    assert!(matches!(
        save(dir.path(), &bad),
        Err(Error::InvalidSettings(_))
    ));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn provider_sends_chat_completion_request_with_keychain_secret() {
    let secrets = FakeSecrets::default();
    secrets.set(LABEL, SECRET).unwrap();
    let record = Arc::new(Mutex::new(Record::default()));
    let transport = FakeTransport {
        record: record.clone(),
        response: response(),
    };
    let provider =
        OpenAiCompatibleProvider::new(settings().provider, Box::new(secrets), Box::new(transport));
    let request = CompletionRequest {
        messages: vec![Message::user("summarize this")],
    };

    provider.complete(&request).unwrap();

    let record = record.lock().unwrap();
    assert_eq!(record.calls, 1);
    assert_eq!(record.url, "https://api.example.test/v1/chat/completions");
    assert_eq!(record.bearer, format!("Bearer {SECRET}"));
    let body = String::from_utf8(record.body.clone()).unwrap();
    assert!(body.contains("\"model\":\""), "body: {body}");
    assert!(body.contains("\"stream\":false"), "body: {body}");
    assert!(body.contains("summarize this"), "body: {body}");
    assert!(!body.contains(SECRET), "body: {body}");
}

#[test]
fn response_is_parsed_into_a_completion() {
    let secrets = FakeSecrets::default();
    secrets.set(LABEL, SECRET).unwrap();
    let provider = OpenAiCompatibleProvider::new(
        settings().provider,
        Box::new(secrets),
        Box::new(FakeTransport {
            record: Arc::new(Mutex::new(Record::default())),
            response: response(),
        }),
    );

    let completion = provider
        .complete(&CompletionRequest {
            messages: vec![Message::user("summarize this")],
        })
        .unwrap();

    assert_eq!(completion.text, "drafted text");
    assert_eq!(completion.model, MODEL);
}

#[test]
fn missing_secret_stops_before_any_request() {
    let record = Arc::new(Mutex::new(Record::default()));
    let provider = OpenAiCompatibleProvider::new(
        settings().provider,
        Box::new(FakeSecrets::default()),
        Box::new(FakeTransport {
            record: record.clone(),
            response: response(),
        }),
    );

    let result = provider.complete(&CompletionRequest {
        messages: vec![Message::user("summarize this")],
    });

    assert!(matches!(result, Err(Error::MissingSecret(_))));
    assert_eq!(record.lock().unwrap().calls, 0);
}

#[test]
fn provider_is_usable_through_the_trait() {
    let secrets = FakeSecrets::default();
    secrets.set(LABEL, SECRET).unwrap();
    let provider: Box<dyn Provider> = Box::new(OpenAiCompatibleProvider::new(
        settings().provider,
        Box::new(secrets),
        Box::new(FakeTransport {
            record: Arc::new(Mutex::new(Record::default())),
            response: response(),
        }),
    ));

    let completion = provider
        .complete(&CompletionRequest {
            messages: vec![Message::user("summarize this")],
        })
        .unwrap();

    assert_eq!(completion.text, "drafted text");
}

#[test]
fn keychain_store_implements_the_secret_store_trait() {
    fn assert_secret_store<T: SecretStore>() {}
    assert_secret_store::<KeychainStore>();
}
