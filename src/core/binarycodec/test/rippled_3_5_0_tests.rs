//! Vectors for the types and fields rippled 3.5.0 added to `server_definitions`.
//!
//! The amendments behind the new transaction types (`ConfidentialMPTKeyRotation`
//! and `Cosign`) are unsupported in 3.5.0, so no network has validated one yet.
//! The expected blobs come from xrpl.js's `ripple-binary-codec` 3.0.0, loaded
//! with the same `server_definitions` response as `definitions.json`.

use super::*;

const FIXTURES: &str = include_str!("../test_data/rippled-3.5.0-fixtures.json");

#[derive(serde::Deserialize)]
struct Fixture {
    name: String,
    json: serde_json::Value,
    binary: String,
}

#[test]
fn test_rippled_3_5_0_fixtures_encode_and_decode() {
    let fixtures: Vec<Fixture> = serde_json::from_str(FIXTURES).expect("fixtures");
    assert_eq!(fixtures.len(), 6);

    for fixture in fixtures {
        let encoded = encode(&fixture.json)
            .unwrap_or_else(|e| panic!("{}: encode failed: {:?}", fixture.name, e));
        assert_eq!(encoded, fixture.binary, "{}: encode", fixture.name);

        let decoded = decode(&fixture.binary)
            .unwrap_or_else(|e| panic!("{}: decode failed: {:?}", fixture.name, e));
        assert_eq!(decoded, fixture.json, "{}: decode", fixture.name);
    }
}
