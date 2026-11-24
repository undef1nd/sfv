#![no_main]

use libfuzzer_sys::fuzz_target;

#[derive(arbitrary::Arbitrary, Debug)]
struct Input<'a> {
    data: &'a [u8],
    version: sfv::Version,
}

fn check<'a, T>(
    input: &Input<'a>,
    parse_ignored: impl FnOnce(sfv::Parser<'a>, sfv::visitor::Ignored) -> Result<(), sfv::Error>,
) where
    T: sfv::FieldType + PartialEq + std::fmt::Debug,
{
    let parser = || sfv::Parser::new(input.data).with_version(input.version);

    let parsed = parser().parse::<T>();
    let ignored = parse_ignored(parser(), sfv::visitor::Ignored);
    assert_eq!(parsed.is_ok(), ignored.is_ok());

    if let Ok(val) = parsed
        && let Some(serialized) = val.serialize().into()
    {
        let reparsed = sfv::Parser::new(&serialized)
            .with_version(input.version)
            .parse::<T>()
            .unwrap();
        assert_eq!(reparsed, val);
    }
}

fuzz_target!(|input: Input| {
    check::<sfv::Dictionary>(&input, sfv::Parser::parse_dictionary_with_visitor);
    check::<sfv::List>(&input, sfv::Parser::parse_list_with_visitor);
    check::<sfv::Item>(&input, sfv::Parser::parse_item_with_visitor);
});
