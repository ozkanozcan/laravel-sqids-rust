//! The framework-independent core: connections, encoding, decoding, errors and secrecy.

use laravel_sqids::{ConnectionConfig, Error, ManagerConfig, SqidsManager};

const ALPHABET: &str = "k3G7QAe51FCsPW92uEOyq4Bi0Vx6zIhTjZpSMnoDtwYrLfmUavKcdHlJ8gbRXN";

fn manager() -> SqidsManager {
    SqidsManager::new(
        ManagerConfig::default()
            .connection("padded", ConnectionConfig::new().min_length(12))
            .connection("custom", ConnectionConfig::new().alphabet(ALPHABET))
            .connection("blocking", ConnectionConfig::new().blocklist(["86Rf07"])),
    )
    .expect("valid configuration")
}

#[test]
fn the_default_connection_matches_the_official_sqids_vectors() {
    let sqids = manager();

    assert_eq!(sqids.default_name(), "main");
    assert_eq!(sqids.encode(&[1, 2, 3]).as_deref(), Ok("86Rf07"));
    assert_eq!(sqids.encode_one(0).as_deref(), Ok("bM"));
    assert_eq!(sqids.encode_one(1).as_deref(), Ok("Uk"));
    assert_eq!(sqids.decode("86Rf07"), vec![1, 2, 3]);
    assert_eq!(sqids.decode_one("Uk"), Some(1));
}

#[test]
fn an_empty_slice_encodes_to_an_empty_string_and_nonsense_decodes_to_nothing() {
    let sqids = manager();

    assert_eq!(sqids.encode(&[]).as_deref(), Ok(""));
    assert!(sqids.decode("").is_empty());
    assert!(sqids.decode("!!!").is_empty());
    assert_eq!(sqids.decode_one("!!!"), None);
}

#[test]
fn round_trips_large_numbers() {
    let sqids = manager();

    for number in [0, 1, 99, 2_u64.pow(40), u64::from(u32::MAX), i64::MAX as u64] {
        let id = sqids.encode_one(number).expect("encodes");

        assert_eq!(sqids.decode_one(&id), Some(number));
    }
}

#[test]
fn connections_have_their_own_settings() {
    let sqids = manager();

    let padded = sqids.connection("padded").expect("configured");
    assert!(padded.encode_one(1).expect("encodes").len() >= 12);

    let custom = sqids.connection("custom").expect("configured");
    let id = custom.encode_one(1).expect("encodes");
    assert!(id.chars().all(|c| ALPHABET.contains(c)));
    assert_ne!(id, sqids.encode_one(1).expect("encodes"));
    assert_eq!(custom.decode_one(&id), Some(1));

    let blocking = sqids.connection("blocking").expect("configured");
    let avoided = blocking.encode(&[1, 2, 3]).expect("encodes");
    assert_ne!(avoided, "86Rf07");
    assert_eq!(blocking.decode(&avoided), vec![1, 2, 3]);
    assert_eq!(blocking.name(), "blocking");
}

#[test]
fn the_default_can_be_changed() {
    let sqids = SqidsManager::new(
        ManagerConfig::default()
            .connection("padded", ConnectionConfig::new().min_length(8))
            .default_connection("padded"),
    )
    .expect("valid configuration");

    assert_eq!(sqids.default_name(), "padded");
    assert!(sqids.encode_one(1).expect("encodes").len() >= 8);
    assert_eq!(sqids.connection_names().collect::<Vec<_>>(), ["main", "padded"]);
}

#[test]
fn decode_one_demands_exactly_one_number_in_canonical_form() {
    let sqids = manager();

    assert_eq!(sqids.decode_one("86Rf07"), None, "three numbers");
    // Sqids decodes this to 1 too, but the canonical id for 1 is `Uk`.
    assert_eq!(sqids.decode("art"), vec![1]);
    assert_eq!(sqids.decode_one("art"), None);
}

#[test]
fn unknown_and_invalid_connections_are_typed_errors() {
    let sqids = manager();
    assert_eq!(
        sqids.connection("nope").unwrap_err(),
        Error::UnknownConnection("nope".to_owned())
    );

    let missing_default = SqidsManager::new(ManagerConfig::default().default_connection("nope"));
    assert_eq!(
        missing_default.unwrap_err(),
        Error::UnknownConnection("nope".to_owned())
    );

    for alphabet in ["ab", "aabcdef", "abcdéf"] {
        let error = SqidsManager::new(ManagerConfig::single(ConnectionConfig::new().alphabet(alphabet))).unwrap_err();

        assert!(
            matches!(error, Error::InvalidConnection { ref name, .. } if name == "main"),
            "{error}"
        );
    }
}

#[test]
fn debug_output_never_shows_the_alphabet() {
    let settings = ConnectionConfig::new().alphabet(ALPHABET);

    assert!(!format!("{settings:?}").contains(ALPHABET));
    assert!(!format!("{:?}", ManagerConfig::single(settings)).contains(ALPHABET));
}
