//! process's descriptor validates and lists its functions.
#![allow(unsafe_code)]

use xetal_ext_sdk::abi::validate_descriptor;

#[test]
fn descriptor() {
    let ext =
        unsafe { validate_descriptor(xetal_ext_process::__xetal_extension::descriptor()) }.unwrap();
    assert_eq!(ext.name(), "process");
    assert_eq!(ext.functions().len(), 30);
    assert_eq!(ext.function("spec").unwrap().signature(), "Char -> Int");
    assert_eq!(
        ext.function("input_bytes").unwrap().signature(),
        "Int -> Byte -> Int"
    );
    assert_eq!(
        ext.function("out_bytes").unwrap().signature(),
        "Int -> Byte"
    );
}
