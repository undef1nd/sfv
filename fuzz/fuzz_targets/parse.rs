#![no_main]

use libfuzzer_sys::fuzz_target;

fn check_version<'a, T>(
    data: &'a [u8],
    version: sfv::Version,
    parse_ignored: impl FnOnce(sfv::Parser<'a>, sfv::visitor::Ignored) -> Result<(), sfv::Error>,
) -> Result<T, sfv::Error>
where
    T: sfv::FieldType + PartialEq + std::fmt::Debug,
{
    let parser = || sfv::Parser::new(data).with_version(version);

    let parsed = parser().parse::<T>();
    let ignored = parse_ignored(parser(), sfv::visitor::Ignored);
    assert_eq!(parsed.as_ref().err(), ignored.as_ref().err());

    match &parsed {
        Ok(val) => {
            if let Some(serialized) = val.serialize().into() {
                let reparsed = sfv::Parser::new(&serialized)
                    .with_version(version)
                    .parse::<T>();
                assert_eq!(reparsed.as_ref(), Ok(val));
            }
        }
        Err(err) => {
            if let Some(index) = err.index() {
                assert!(index <= data.len());
            }
        }
    }

    parsed
}

fn check<'a, T>(
    data: &'a [u8],
    parse_ignored: impl Copy + FnOnce(sfv::Parser<'a>, sfv::visitor::Ignored) -> Result<(), sfv::Error>,
) where
    T: sfv::FieldType + PartialEq + std::fmt::Debug,
{
    let rfc9651 = check_version::<T>(data, sfv::Version::Rfc9651, parse_ignored);
    let rfc8941 = check_version::<T>(data, sfv::Version::Rfc8941, parse_ignored);

    // RFC 9651 is a strict superset of RFC 8941.
    if let Ok(val_8941) = rfc8941 {
        assert_eq!(rfc9651, Ok(val_8941));
    }
}

fuzz_target!(|data: &[u8]| {
    check::<sfv::Dictionary>(data, sfv::Parser::parse_dictionary_with_visitor);
    check::<sfv::List>(data, sfv::Parser::parse_list_with_visitor);
    check::<sfv::Item>(data, sfv::Parser::parse_item_with_visitor);
});
