#![no_main]

use std::ops::Deref;

use libfuzzer_sys::fuzz_target;

fn check<R, O>(
    data: &[u8],
    allow_empty: bool,
    from_bytes: fn(&[u8]) -> Result<&R, sfv::Error>,
    from_str: fn(&str) -> Result<&R, sfv::Error>,
    constant: fn(&str) -> &R,
    from_string: fn(String) -> Result<O, (sfv::Error, String)>,
    as_str: fn(&R) -> &str,
) where
    R: ?Sized + Eq + std::fmt::Debug + ToOwned<Owned = O>,
    O: Eq + std::fmt::Debug + Deref<Target = R>,
{
    match from_bytes(data) {
        Ok(val) => {
            let s = as_str(val);
            assert_eq!(s.as_bytes(), data);
            assert_eq!(from_str(s), Ok(val));
            assert_eq!(constant(s), val);

            let owned = val.to_owned();
            assert_eq!(&*owned, val);
            assert_eq!(from_string(s.to_owned()), Ok(owned));
        }
        Err(err) => {
            if let Ok(s) = std::str::from_utf8(data) {
                assert_eq!(from_str(s), Err(err.clone()));
                assert_eq!(from_string(s.to_owned()), Err((err.clone(), s.to_owned())));
            }

            if data.is_empty() {
                assert!(!allow_empty);
                assert_eq!(err.index(), None);
            } else {
                let index = err.index().unwrap();
                assert!(index < data.len());
                if allow_empty || index > 0 {
                    assert!(from_bytes(&data[..index]).is_ok());
                }
            }
        }
    }
}

fuzz_target!(|data: &[u8]| {
    check(
        data,
        false,
        sfv::KeyRef::from_bytes,
        sfv::KeyRef::from_str,
        sfv::KeyRef::constant,
        sfv::Key::from_string,
        sfv::KeyRef::as_str,
    );
    check(
        data,
        false,
        sfv::TokenRef::from_bytes,
        sfv::TokenRef::from_str,
        sfv::TokenRef::constant,
        sfv::Token::from_string,
        sfv::TokenRef::as_str,
    );
    check(
        data,
        true,
        sfv::StringRef::from_bytes,
        sfv::StringRef::from_str,
        sfv::StringRef::constant,
        sfv::String::from_string,
        sfv::StringRef::as_str,
    );
});
