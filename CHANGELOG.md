# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [[Incomplete]]

- Performance Benchmarks
- Utility functions

## [[Unreleased]]

### Added

- Support for the [`TokenEscrow` amendment (XLS-85)](https://xls.xrpl.org/xls/XLS-0085-token-escrow.html) on `EscrowCreate` (part of [#159](https://github.com/XRPLF/xrpl-rust/issues/159)): `EscrowCreate.amount` is an `Amount`, so an escrow can hold XRP, an issued (trust-line) token, or an MPT. A trust-line token's issuer needs `asfAllowTrustLineLocking`, and an MPT issuance needs `lsfMPTCanEscrow`; the ledger checks both.
- `EscrowCreate::get_errors()` refuses two cases rippled 3.4.1's `EscrowCreate::preflight` refuses, the same for XRP and tokens: no `FinishAfter` and no `CancelAfter` (`temBAD_EXPIRATION`), and no `Condition` without `FinishAfter` (`temMALFORMED`). It also refuses a `Condition` that rippled's decoder (`Condition::deserialize`) would refuse: it must be a DER PREIMAGE-SHA-256 crypto-condition of at most 128 bytes, with a 32-byte fingerprint, a cost of at most 128, and no trailing bytes. The decoder is ported from rippled, with its ISC notice. Previously an empty or malformed condition passed `get_errors()`, was signed, and was only refused by the server. Preflight's amount checks are not repeated here.
- Support for the [`LendingProtocol` amendment (XLS-66)](https://github.com/XRPLF/XRPL-Standards/pull/192): the `LoanBrokerSet`, `LoanBrokerDelete`, `LoanBrokerCoverDeposit`, `LoanBrokerCoverWithdraw`, `LoanBrokerCoverClawback`, `LoanSet`, `LoanPay`, `LoanManage` and `LoanDelete` transactions, the `Loan` and `LoanBroker` ledger objects, and `signing::sign_loan_set_by_counterparty` ([#162](https://github.com/XRPLF/xrpl-rust/pull/162)).
- Support for the `LendingProtocolV1_1` amendment ([XLS-0058](https://github.com/XRPLF/XRPL-Standards/pull/582), [XLS-0066 V1_1](https://github.com/XRPLF/XRPL-Standards/pull/587)): close-ended vaults (`VaultKind`, `SubscriptionDate` and `RedemptionDate` on `VaultCreate` and on the `Vault` ledger object) and `VaultDelete.MemoData`.
- `CredentialIDs` on `VaultWithdraw` and `LoanBrokerCoverWithdraw`, which rippled gates on `Credentials` plus `fixCleanup3_4_0` (`checkExtraFeatures` on both transactors) rather than on `LendingProtocolV1_1`.
- Support for the `fixCleanup3_4_0` counterparty signer prefixes: `encode_for_signing_counterparty` (`"CPT\0"`) and `encode_for_multisigning_counterparty` (`"CPM\0"`), used by `signing::sign_loan_set_by_counterparty`. **These signatures are only valid where `fixCleanup3_4_0` is enabled:** a server without that amendment expects every signature to cover the plain transaction prefix regardless of role (rippled `signingPrefix`), so a `LoanSet` signed here is rejected on a network that has `LendingProtocol` but not `fixCleanup3_4_0`. Neither amendment is enabled on Mainnet or Testnet today; xrpl.js and xrpl-py behave the same way.
- `signing::combine_loan_set_counterparty_signers`, which merges counterparty signatures produced independently — on separate machines, say — returning the combined `LoanSet` built from the signed inputs.
- `signing::CounterpartySigningMode`, the third argument to `sign_loan_set_by_counterparty`: `Single`, `Multisign`, or `MultisignAs(account)` for a wallet signing with that account's RegularKey (parity with xrpl.js's `opts.multisign?: boolean | string`).
- `autofill` now covers a `LoanSet`'s counterparty signatures in the `Fee`, reading the counterparty's signer list (and resolving the counterparty from `LoanBrokerID` when the borrower submits the transaction). `Fee` is a signing field and so cannot be raised once the first party has signed, which previously made this the caller's problem.
- `ledger_entry` selectors for `Loan` and `LoanBroker` (`LoanIdentifier` and `LoanBrokerIdentifier`).
- **`GenericRequest`:** an untyped, catch-all request type for XRPL RPC commands that don't have a dedicated typed model yet (e.g. `ledger_accept` on standalone rippled, `server_state`). Accepts a `command` string plus a free-form `params: serde_json::Map<String, Value>` bag; `Serialize` flattens `params` alongside `command`/`id` and strips any collision with those reserved keys. Slots into `XRPLRequest::Generic` and the existing `Request` trait so it flows through `client.request(...)` unchanged.

### Changed

- **Breaking:** `EscrowCreate.amount` is now `Amount<'a>` instead of `XRPAmount<'a>`, and `EscrowCreate::new` takes `impl Into<Amount<'a>>`.
  - `EscrowCreate::new(..)` with a concrete `XRPAmount` compiles unchanged.
  - A struct literal or a field assignment needs a conversion: `EscrowCreate { amount: xrp.into(), .. }` or `Amount::XRPAmount(xrp)`.
  - Code that reads the field (for example `escrow.amount.0`) matches on `Amount::XRPAmount(..)`.
  - An amount whose type was inferred at the call to `new` (`"10000".into()`, `Default::default()`, `.parse()?`) needs the type named, as in `XRPAmount::from("10000")`.
  - `get_errors()` is stricter at run time: an escrow with no expiry, `CancelAfter` alone without a `Condition`, or a malformed `Condition` is now refused before signing.
- `definitions.json` regenerated from `server_definitions` on rippled 3.4.0-rc1: adds the `LendingProtocolV1_1` fields (`VaultKind`, `SubscriptionDate`, `RedemptionDate`, `LEVersion`), the smart-contract and confidential-MPT key-epoch fields, six new transaction results, and the `SponsorshipSet` / `EscrowCreate` format updates; drops the Hooks fields, which rippled no longer supports. No existing field's code, type or signing flag changed.
- **Breaking:** Confidential MPT decryption uses mpt-crypto's Baby-Step Giant-Step solver instead of a brute-force search capped at 1,000,000, so any MPT balance can be decrypted. The range-based `encrypt::decrypt_in_range` and `confidential::decrypt_balance_in_range` are replaced by `encrypt::decrypt_with_bits` and `confidential::decrypt_balance_bounded`. Decryption time now grows with the amount, where the old search always ran its full range.
- **Breaking:** `mpt-crypto-sys`'s bindings are regenerated from mpt-crypto 1.1.0-rc1: `mpt_decrypt_amount` takes 3 arguments instead of 5, and the release's key rotation, mirror update and balance recovery functions are now bound (not yet wrapped by `mpt-crypto`).
- **Breaking:** `XRPLSubmitAndWaitException::SubmissionFailed` changed from the tuple variant `SubmissionFailed(String)` to the struct variant `SubmissionFailed { result_code: String, message: Option<String> }`. Callers that pattern-matched on `SubmissionFailed(msg)` must now match `SubmissionFailed { result_code, message }` — the code (`temBAD_SIGNATURE`, `tecUNFUNDED_PAYMENT`, `txnNotFound`, ...) is available without substring-parsing the `Display` string. See [#371](https://github.com/XRPLF/xrpl-rust/issues/371) for the follow-up on typing the code itself.
- Both polling-timeout paths in `wait_for_final_transaction_result` now surface `XRPLSubmitAndWaitException::SubmissionTimeout` (retaining the ledger-sequence context). Previously the retry-cap branch (`c > 20`) returned `SubmissionTimeout` while the after-loop fall-through returned `SubmissionFailed { "submission_timeout" }`; `SubmissionFailed` is now reserved for definite rippled result codes.

### Fixed

- The `PathSet` binary codec now understands the MPT path step type bit (`0x40`, `rippled`'s `STPathElement::TypeMpt`) and reads the 24-byte issuance id that follows it, exposed as `mpt_issuance_id` to match `Issue`, `Amount`, and xrpl.js.
- `BinaryParser::read` now bounds-checks before slicing, returning `UnexpectedParserSkipOverflow` for a field whose declared length runs past the end of the input.
- A `0x00` or `0xFF` byte where a path step is expected now terminates the path rather than being read as a zero-field step, and an empty path is rejected on both the encode and decode paths, matching `rippled`'s `"empty path"`. A path step carrying none of the four encodable keys is likewise rejected with `XRPLBinaryCodecException::EmptyPathStep` rather than encoded as the single `0x00` byte that ends a path set.
- **Behaviour change:** a path step type byte carrying any bit outside `TypeAll` (`0x01 | 0x10 | 0x20 | 0x40`) is now rejected with `XRPLBinaryCodecException::UnknownPathStepType` instead of being silently skipped, and `Currency` combined with MPT is rejected with `MutuallyExclusivePathStepFields`. `Issuer` combined with MPT is accepted, matching `rippled`, which reads the issuance id followed by the issuer.
- `SubmissionTimeout` `Display` text no longer claims the validated ledger sequence is "greater than" the `LastLedgerSequence` — the retry-cap path can fire while `validated < last`, and the after-loop path also fires on the equality case. Reworded to focus on the outcome (`Transaction not validated before LastLedgerSequence Y (latest validated ledger: X)`) so both paths render correctly.
- secp256k1 secret-key range check now uses libsecp256k1's constant-time `SecretKey::from_byte_array` instead of `crypto-bigint`, and correctly rejects a candidate equal to the curve order. Removes the direct `crypto-bigint` dependency ([RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387)).
- Upgraded `ed25519-dalek` from 2.x to 3.0, which moves `curve25519-dalek` from 4.1.3 to 5.1+ and picks up the fix for the scalar multiplication bug in its AVX-512 backend ([RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620)). `curve25519-dalek` 5.1 is also required directly, because `ed25519-dalek` 3.0 on its own still accepts the affected 5.0.0. Ed25519 key derivation, signatures and verification are unchanged. `ed25519-dalek` 3.0 requires Rust 1.85 or later, and the `From<ed25519_dalek::ed25519::Error>` impl on `XRPLKeypairsException` now refers to the `ed25519` 3.x error type.

## [[v1.3.0]]

### Added

- Support for [XLS-0094D DynamicMPT](https://github.com/XRPLF/XRPL-Standards/pull/583).
- **XLS-0096 Confidential MPT:** support for the [XLS-0096 ConfidentialTransfer amendment](https://github.com/XRPLF/XRPL-Standards/tree/master/XLS-0096-confidential-mpt). Adds the vendored `mpt-crypto` native crypto library via the internal `mpt-crypto` (safe Rust wrappers) and `mpt-crypto-sys` (FFI bindings, statically linked) crates.

## [[v1.2.0]]

### Added

- **XLS-33 Multi-Purpose Tokens (MPT):** full support for the [XLS-0033 MPTokensV1 amendment](https://github.com/XRPLF/XRPL-Standards/tree/master/XLS-0033-multi-purpose-tokens).
  - **Binary codec:** `Hash192` type for `MPTokenIssuanceID`; MPT amount encode/decode (UInt64 as base-10 string); `AssetScale` (UInt8) and `MPTAmount`/`MaximumAmount`/`OutstandingAmount` field support.
  - **Amount/Currency:** `MPTAmount` and `MPTCurrency` variants in `Amount`/`Currency` enums; digit-only value validation; `i64::MAX` upper-bound enforcement; `is_mpt()` helper.
  - **Transaction models:** `MPTokenIssuanceCreate`, `MPTokenIssuanceDestroy`, `MPTokenIssuanceSet`, `MPTokenAuthorize`; `Clawback` extended with `MPTAmount` support and optional `Holder` field.
  - **Ledger objects:** `MPToken` and `MPTokenIssuance` with `LockedAmount`, `MPTokenIssuanceMutableFlag` bitmask, and non-null index validation.
  - **Requests:** `AccountObjectType::MptIssuance` and `Mptoken` variants.
  - **Integration tests:** full MPT lifecycle end-to-end (create issuance, holder opt-in, lock/unlock, clawback).
- **XLS-65 Single Asset Vault:** support for the XLS-0065 Single Asset Vault amendment. Adds the `Vault` ledger object; `VaultCreate`, `VaultSet`, `VaultDelete`, `VaultDeposit`, `VaultWithdraw`, and `VaultClawback` transactions; the `vault_info` request and result; `ledger_entry` vault lookup; and the `AccountObjectType::Vault` filter.
- **XLS-47 Price Oracle:** support for the XLS-0047 PriceOracle amendment. Adds the `Oracle` ledger object; `OracleSet` and `OracleDelete` transactions; the `get_aggregate_price` request and result; `ledger_entry` oracle lookup; and the `AccountObjectType::Oracle` filter.
- **XLS-89 MPTokenMetadata:** `utils::mptoken_metadata` helpers to encode, decode, validate, and warn on MPT metadata (`encode_mptoken_metadata`, `decode_mptoken_metadata`, `validate_mptoken_metadata`, `mptoken_metadata_warning`).
- **XLS-39 Clawback:** adds the `Clawback` transaction and the `lsfAllowTrustLineClawback` (`AccountSet`) flag.
- **XLS-70 Credentials:** adds `CredentialCreate`, `CredentialAccept`, and `CredentialDelete` transactions, the `Credential` ledger object, and credential-based `DepositPreauth` fields.
- **Decentralized Identity (DID):** adds the `DIDSet` and `DIDDelete` transactions and the `DID` ledger object.
- New `xrpl::signing` module containing the pure-crypto signing helpers (`sign`, `multisign`, `prepare_transaction`) extracted from `asynch::transaction` and `transaction`. Available with just `core + models + wallet` features (no `helpers`/runtime/client dependency). The legacy paths `asynch::transaction::sign` and `transaction::multisign` are preserved as re-exports for backward compatibility.
- Expanded unit-test coverage and raised CI thresholds: lines `73 → 83`, regions `75 → 85`, functions `67 → 73`.
- Codecov integration with per-PR project (≥83%) and patch (≥80% on new/modified lines) gates.
- Integration-test coverage gate: a CI workflow runs all five integration test binaries under `cargo-llvm-cov`, uploads to codecov under an `integration` flag, and gates the project at ≥65%.

### Changed

- **Breaking:** `Amount::is_issued_currency()` now returns `false` for `MPTAmount`. Previously it returned `!is_xrp()`, so any non-XRP amount yielded `true`. With the introduction of the `MPTAmount` variant, callers that used `is_issued_currency()` as a proxy for "not XRP" must be updated to also check `is_mpt()`. Use the new `is_mpt()` helper for MPT-specific branches.
- Unit-test and integration-test coverage are now scoped via Cargo feature flags rather than path regex. The unit-test workflow builds with `--no-default-features --features std,core,utils,wallet,models`, so integration-territory code (CLI, async clients, sync wrappers, faucet) simply isn't compiled and doesn't appear in the unit coverage report.
- Network-dependent inline tests in `src/asynch/transaction/` and `src/asynch/wallet/` (`test_autofill_txn`, `test_autofill_and_sign`, `test_submit_and_wait`, `test_generate_faucet_wallet`) are now gated behind `feature = "integration"` so `cargo test --release` is hermetic by default.
- Codecov **patch** coverage is now gated per flag (separate `unit` and `integration` sections) rather than a single combined gate.

### Fixed

- Non-cryptographic RNG (`Hc128Rng`) was being used for wallet seed generation; replaced with `OsRng` so all key material is sourced from the OS entropy pool (closes #286).
- `RipplePathFind::destination_amount` changed from `Currency<'a>` to `Amount<'a>` to match the XRPL wire format.
- `NoRippleCheckRole` no longer serializes with the `#[serde(tag = "role")]` discriminator; now emits a plain `snake_case` string matching the XRPL wire format.
- `is_success()` now reports success correctly for responses deserialized into typed `XRPLResult` variants (e.g. `ServerInfo`); it consults the preserved raw result JSON instead of the re-serialized typed value.
- `get_latest_open_ledger_sequence` now uses the `ledger_current` request; it previously sent `ledger { ledger_index: "open" }`, which rippled rejects with `invalidParams`.

## [[v1.1.0]]

- `DepositPreauth` ledger object: `authorize` field changed from `Cow<'a, str>` to `Option<Cow<'a, str>>` to support XLS-70 credential-based preauthorization. The `new()` constructor is unchanged (still accepts non-optional `authorize`), but direct struct construction must wrap the value in `Some(...)`.
- `credential_ids` field on `AccountDelete`, `Payment`, `EscrowFinish`, `PaymentChannelClaim`, and `credentials` on `DepositAuthorized` request changed from `Option<Cow<'a, [Cow<'a, str>]>>` to `Option<Vec<Cow<'a, str>>>` for reliable serde round-trip.

### Added

- Implemented full deserialization from hex binary back to JSON, update `definitions.json` to `xrpl.js` latest, added all codec test fixtures from xrpl.js and implemented tests for all of them.
- Added integration tests for all transaction types, refactored to separate files.
- Added initial XLS-70 Credentials model support (`CredentialCreate`, `CredentialAccept`, `CredentialDelete`, `Credential` ledger object, and credential-based `DepositPreauth` fields).

### Fixed

- Fixed serialization issues for `PathSet`, `Issue`, and `STArray` types.

## [[v1.0.0]]

- Initial production release
- command line interface
- automated market maker
- utility functions
- sidechain support

## [[v.0.6.0]]

- Added CLI interface
- missing network_id member added to server info response
- server_state_duration_us in server info type changed to str

## [[v0.5.0]]

- add missing NFT request models
- add `parse_nftoken_id` and `get_nftoken_id` utility functions
- complete existing result models and add NFT result models
- add transaction `Metadata` models
- fix serialization issue where null values were tried to be serialized
- fix multisigning bug, because `signing_pub_key` is not set for multisigning but it is required, so it's just an empty string
- add transaction response models
- add integration tests with XRPL test net.

## [[v0.4.0]]

- add amm support
  - Transaction models
  - Transaction signing
  - Request models
- add sidechain support
  - Transaction models
  - Transaction signing
- improve errorhandling utilizing thiserror
- simplifying feature flags

## [[v0.3.0]]

- Examples
  - Wallet from seed
  - New wallet generation
  - Client requests
- make `new` methods of models public
- add `AsyncWebSocketClient` and `WebSocketClient`
- add `AsyncJsonRpcClient` and `JsonRpcClient`
- update dependencies
- add devcontainer
- add transaction helpers and signing
- add account helpers
- add ledger helpers
- add wallet helpers

---

## [[v0.2.0-beta]]

### Added

- Request models
- Transaction models
- Ledger models
- Utilize `anyhow` and `thiserror` for models
- Utilities regarding `serde` crate
- Utilities regarding `anyhow` crate

### Changed

- Use `serde_with` to reduce repetitive serialization skip attribute tags
- Use `strum_macros::Display` instead of manual `core::fmt::Display`
- Use `strum_macros::Display` for `CryptoAlgorithm` enum
- Separated `Currency` to `Currency` (`IssuedCurrency`, `XRP`) and `Amount` (`IssuedCurrencyAmount`, `XRPAmount`)
- Make `Wallet` fields public
- Updated crates:
  - secp256k1
  - crypto-bigint
  - serde_with
  - criterion

### Fixed

- Broken documentation link
- Flatten hex exceptions missed from previous pass

---

## [v0.1.1] - 2021-10-28

Initial core release.

### Added

- All Core functionality working with unit tests
