use std::{borrow::BorrowMut, sync::LazyLock};

use gungraun::{Sandbox, prelude::*};
use sfv::{
    Decimal, Dictionary, DictionarySerializer, Error, FieldType, Item, ItemSerializer, List,
    ListSerializer, Parser, TokenRef, integer, key_ref, string_ref, token_ref, visitor::Ignored,
};

const ITEM_FIXTURE: &str =
    "c29tZXZlcnlsb25nc3RyaW5ndmFsdWVyZXByZXNlbnRlZGFzYnl0ZXNhbnNvbWVvdGhlcmxvbmdsaW5l";
const ITEM_TOKEN: &TokenRef = token_ref(ITEM_FIXTURE);

const LIST_FIXTURE: &str = r#"a, abcdefghigklmnoprst, 123456785686457, 99999999999.999, (), ("somelongstringvalue" "anotherlongstringvalue";key=:c29tZXZlciBsb25nc3RyaW5ndmFsdWVyZXByZXNlbnRlZGFzYnl0ZXM: 145)"#;

const DICT_FIXTURE: &str = r#"a, dict_key2=abcdefghigklmnoprst, dict_key3=123456785686457, dict_key4=("inner-list-member" :aW5uZXItbGlzdC1tZW1iZXI=:);key=aW5uZXItbGlzdC1wYXJhbWV0ZXJz"#;

const STRING_UNESCAPED: &str =
    r#""c29tZXZlcnlsb25nc3RyaW5ndmFsdWVyZXByZXNlbnRlZGFzYnl0ZXNhbnNvbWVvdGhlcmxvbmdsaW5l""#;
const STRING_ESCAPED: &str =
    r#""c29tZXZlYy\\\"b25nc3RyaW5ndmFsdWVyZXByZXNlbnRlZGFzYnl0ZXNhbnNvbWVvdGhlcmxvbmdsaW5l""#;

const DISPLAY_STRING_UNESCAPED: &str =
    r#"%"c29tZXZlcnlsb25nc3RyaW5ndmFsdWVyZXByZXNlbnRlZGFzYnl0ZXNhbnNvbWVvdGhlcmxvbmdsaW5l""#;
const DISPLAY_STRING_ESCAPED: &str = r#"%"c29tZXZlYy%e2%82%ac29uZ3N0cmluZ3ZhbHVlcmVwcmVzZW50ZWRhc2J5dGVzYW5zb21lb3RoZXJsb25nbGluZSI""#;

static PARSED_ITEM: LazyLock<Item> = LazyLock::new(|| Parser::new(ITEM_FIXTURE).parse().unwrap());
static PARSED_LIST: LazyLock<List> = LazyLock::new(|| Parser::new(LIST_FIXTURE).parse().unwrap());
static PARSED_DICT: LazyLock<Dictionary> =
    LazyLock::new(|| Parser::new(DICT_FIXTURE).parse().unwrap());

fn setup_buffer() -> String {
    String::with_capacity(256)
}

fn assert_ok<T>(res: Result<T, Error>) {
    res.unwrap();
}

fn assert_serialized<R: Into<Option<String>>>(res: R) {
    assert_ne!(res.into().unwrap(), "");
}

fn serialize_item_ref<W: BorrowMut<String>>(ser: ItemSerializer<W>) -> W {
    ser.bare_item(ITEM_TOKEN).finish()
}

fn serialize_list_ref<W: BorrowMut<String>>(mut ser: ListSerializer<W>) -> Option<W> {
    ser.bare_item(const { token_ref("a") });
    ser.bare_item(const { token_ref("abcdefghigklmnoprst") });
    ser.bare_item(const { integer(123_456_785_686_457) });
    ser.bare_item(const { Decimal::from_integer_scaled_1000(integer(99_999_999_999_999)) });
    _ = ser.inner_list();
    {
        let mut ser = ser.inner_list();
        ser.bare_item(const { string_ref("somelongstringvalue") });
        ser.bare_item(const { string_ref("anotherlongstringvalue") })
            .parameter(
                const { key_ref("key") },
                b"somever longstringvaluerepresentedasbytes",
            );
        ser.bare_item(145);
    }
    ser.finish()
}

fn serialize_dict_ref<W: BorrowMut<String>>(mut ser: DictionarySerializer<W>) -> Option<W> {
    ser.bare_item(const { key_ref("a") }, true);
    ser.bare_item(
        const { key_ref("dict_key2") },
        const { token_ref("abcdefghigklmnoprst") },
    );
    ser.bare_item(
        const { key_ref("dict_key3") },
        const { integer(123_456_785_686_457) },
    );
    {
        let mut ser = ser.inner_list(const { key_ref("dict_key4") });
        ser.bare_item(const { string_ref("inner-list-member") });
        ser.bare_item(b"inner-list-member");
        ser.finish().parameter(
            const { key_ref("key") },
            const { token_ref("aW5uZXItbGlzdC1wYXJhbWV0ZXJz") },
        );
    }
    ser.finish()
}

#[library_benchmark(teardown = assert_ok::<Item>)]
#[bench::item(ITEM_FIXTURE)]
#[bench::list(args = (LIST_FIXTURE), teardown = assert_ok::<List>)]
#[bench::dict(args = (DICT_FIXTURE), teardown = assert_ok::<Dictionary>)]
#[bench::string_unescaped(STRING_UNESCAPED)]
#[bench::string_escaped(STRING_ESCAPED)]
#[bench::display_string_unescaped(DISPLAY_STRING_UNESCAPED)]
#[bench::display_string_escaped(DISPLAY_STRING_ESCAPED)]
fn parsing_parsed<T: FieldType>(input: &str) -> Result<T, Error> {
    Parser::new(input).parse()
}

#[library_benchmark(teardown = assert_ok)]
#[bench::item(ITEM_FIXTURE)]
#[bench::string_unescaped(STRING_UNESCAPED)]
#[bench::string_escaped(STRING_ESCAPED)]
#[bench::display_string_unescaped(DISPLAY_STRING_UNESCAPED)]
#[bench::display_string_escaped(DISPLAY_STRING_ESCAPED)]
fn parsing_item_visitor(input: &str) -> Result<(), Error> {
    Parser::new(input).parse_item_with_visitor(Ignored)
}

#[library_benchmark(teardown = assert_ok)]
#[bench::list(LIST_FIXTURE)]
fn parsing_list_visitor(input: &str) -> Result<(), Error> {
    Parser::new(input).parse_list_with_visitor(Ignored)
}

#[library_benchmark(teardown = assert_ok)]
#[bench::dict(DICT_FIXTURE)]
fn parsing_dict_visitor(input: &str) -> Result<(), Error> {
    Parser::new(input).parse_dictionary_with_visitor(Ignored)
}

#[library_benchmark(teardown = assert_serialized)]
#[bench::item(LazyLock::force(&PARSED_ITEM))]
#[bench::list(LazyLock::force(&PARSED_LIST))]
#[bench::dict(LazyLock::force(&PARSED_DICT))]
fn serializing_parsed<T: FieldType>(value: &T) -> T::SerializeResult {
    value.serialize()
}

#[library_benchmark(teardown = assert_serialized)]
fn serializing_item_ref() -> String {
    serialize_item_ref(ItemSerializer::new())
}

#[library_benchmark(setup = setup_buffer, teardown = assert_serialized)]
fn serializing_item_ref_with_buffer(mut buf: String) -> String {
    serialize_item_ref(ItemSerializer::with_buffer(&mut buf));
    buf
}

#[library_benchmark(teardown = assert_serialized)]
fn serializing_list_ref() -> Option<String> {
    serialize_list_ref(ListSerializer::new())
}

#[library_benchmark(setup = setup_buffer, teardown = assert_serialized)]
fn serializing_list_ref_with_buffer(mut buf: String) -> String {
    let _ = serialize_list_ref(ListSerializer::with_buffer(&mut buf));
    buf
}

#[library_benchmark(teardown = assert_serialized)]
fn serializing_dict_ref() -> Option<String> {
    serialize_dict_ref(DictionarySerializer::new())
}

#[library_benchmark(setup = setup_buffer, teardown = assert_serialized)]
fn serializing_dict_ref_with_buffer(mut buf: String) -> String {
    let _ = serialize_dict_ref(DictionarySerializer::with_buffer(&mut buf));
    buf
}

library_benchmark_group!(
    name = parsing,
    benchmarks = [
        parsing_parsed,
        parsing_item_visitor,
        parsing_list_visitor,
        parsing_dict_visitor,
    ]
);

library_benchmark_group!(
    name = serializing,
    benchmarks = [
        serializing_parsed,
        serializing_item_ref,
        serializing_item_ref_with_buffer,
        serializing_list_ref,
        serializing_list_ref_with_buffer,
        serializing_dict_ref,
        serializing_dict_ref_with_buffer,
    ]
);

main!(
    config = LibraryBenchmarkConfig::default().sandbox(Sandbox::new(true)),
    library_benchmark_groups = [parsing, serializing]
);
