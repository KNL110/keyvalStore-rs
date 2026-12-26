use server::store::Store;

#[test]
fn test_set_get() {
    let mut store = Store::new();

    store.set(b"name".to_vec(), b"knl".to_vec());

    assert_eq!(
        store.get(b"name").unwrap(),
        b"knl"
    );
}

#[test]
fn test_missing_key() {
    let store = Store::new();

    assert!(store.get(b"name").is_none());
}

#[test]
fn test_overwrite() {
    let mut store = Store::new();

    store.set(b"name".to_vec(), b"knl".to_vec());
    store.set(b"name".to_vec(), b"redis".to_vec());

    assert_eq!(
        store.get(b"name").unwrap(),
        b"redis"
    );
}

#[test]
fn test_binary_data() {
    let mut store = Store::new();

    store.set(vec![0xFF, 0x00], vec![0xAB, 0xFE]);

    assert_eq!(
        store.get(&[0xFF, 0x00]).unwrap(),
        &[0xAB, 0xFE]
    );
}