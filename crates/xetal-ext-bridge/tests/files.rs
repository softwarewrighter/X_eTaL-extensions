//! Files of bytes reach the store the bridge wraps as bytes, and come
//! back as bytes (`[]B_PUT`, `[]B_GET`): the bridge keeps `ext:` and
//! the facades for itself and passes every other path on.

use xetal_ext_bridge::ExtStore;
use xetal_ext_loader::Registry;
use xetal_store::{Disk, Store};

fn store() -> ExtStore<Disk> {
    ExtStore::new(Disk, Registry::new()).with_facade("Hello.xtl", "l:x := 1\n")
}

#[test]
fn bytes_reach_the_disk_as_bytes_and_come_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("o.bin");
    let path = path.to_str().unwrap();
    // not UTF-8: a store that keeps text would write them marked
    let bytes = [0_u8, 1, 127, 128, 200, 255];
    let store = store();
    store.put_bytes(path, &bytes).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), bytes);
    let whole = store.get_bytes(path, None).unwrap();
    assert_eq!((whole.bytes.as_slice(), whole.size), (&bytes[..], 6));
    // a part of the file, as []B_GET asks for one
    let part = store.get_bytes(path, Some((2, 3))).unwrap();
    assert_eq!(
        (part.bytes.as_slice(), part.size),
        (&[127_u8, 128, 200][..], 6)
    );
    // a file of bytes written by something else is read as it is
    std::fs::write(path, [0xff_u8, 0xfe]).unwrap();
    assert_eq!(store.get_bytes(path, None).unwrap().bytes, [0xff, 0xfe]);
    // a missing file is the wrapped store's error
    let missing = dir.path().join("none.bin");
    assert!(store.get_bytes(missing.to_str().unwrap(), None).is_err());
}

#[test]
fn a_facade_read_as_bytes_is_its_text() {
    let store = store();
    let part = store.get_bytes("Hello.xtl", None).unwrap();
    assert_eq!(part.bytes, b"l:x := 1\n");
    assert_eq!(
        store.get_bytes("Hello.xtl", Some((2, 1))).unwrap().bytes,
        b"x"
    );
}
