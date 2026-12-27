use configparser::ini::Ini;
use std::collections::HashSet;
use std::error::Error;

#[cfg(feature = "indexmap")]
use configparser::ini::WriteOptions;

#[test]
#[allow(clippy::approx_constant)]
fn non_cs() -> Result<(), Box<dyn Error>> {
    let mut config = Ini::new();
    let map = config.load("tests/test.ini")?;
    config.set_comment_symbols(&[';', '#', '!']);
    let inpstring = config.read(
        "defaultvalues=defaultvalues
		[topsecret]
		KFC = the secret herb is orega-
                colon:value after colon
		Empty string =
		None string
        Password=[in-brackets]
		[ spacing ]
			indented=indented
		not indented = not indented				;testcomment
		!modified comment
		[values]#another comment
		Bool = True
		Boolcoerce = 0
		Int = -31415
		Uint = 31415
		Float = 3.1415"
            .to_owned(),
    )?;
    assert_eq!(map, inpstring);
    config.set("DEFAULT", "defaultvalues", Some("notdefault".to_owned()));
    assert_eq!(
        config.get("DEFAULT", "defaultvalues").unwrap(),
        "notdefault"
    );
    config.setstr("DEFAULT", "defaultvalues", Some("defaultvalues"));
    assert_eq!(
        config.get("DEFAULT", "defaultvalues").unwrap(),
        "defaultvalues"
    );
    config.setstr("DEFAULT", "defaultvalues", None);
    config.write("output.ini")?;
    let map2 = config.clone().load("output.ini")?;
    assert_eq!(map2, *config.get_map_ref());
    let map3 = config.clone().read(config.writes())?;
    assert_eq!(map2, map3);
    assert_eq!(config.sections().len(), 4);
    assert_eq!(config.get("DEFAULT", "defaultvalues"), None);
    assert_eq!(
        config.get("topsecret", "KFC").unwrap(),
        "the secret herb is orega-"
    );
    assert_eq!(config.get("topsecret", "Empty string").unwrap(), "");
    assert_eq!(config.get("topsecret", "None string"), None);
    assert_eq!(config.get("spacing", "indented").unwrap(), "indented");
    assert_eq!(
        config.get("spacing", "not indented").unwrap(),
        "not indented"
    );
    assert_eq!(
        config.get("topsecret", "colon").unwrap(),
        "value after colon"
    );
    assert!(config.getbool("values", "Bool")?.unwrap());
    assert!(!config.getboolcoerce("values", "Boolcoerce")?.unwrap());
    assert_eq!(config.getint("values", "Int")?.unwrap(), -31415);
    assert_eq!(config.getuint("values", "Uint")?.unwrap(), 31415);
    assert_eq!(config.getfloat("values", "Float")?.unwrap(), 3.1415);
    assert_eq!(config.getfloat("topsecret", "None string"), Ok(None));
    assert_eq!(
        map["default"]["defaultvalues"].clone().unwrap(),
        "defaultvalues"
    );
    assert_eq!(
        map["topsecret"]["kfc"].clone().unwrap(),
        "the secret herb is orega-"
    );
    assert_eq!(map["topsecret"]["empty string"].clone().unwrap(), "");
    assert_eq!(map["topsecret"]["none string"], None);
    assert_eq!(map["spacing"]["indented"].clone().unwrap(), "indented");
    assert_eq!(
        map["spacing"]["not indented"].clone().unwrap(),
        "not indented"
    );
    let mut config2 = config.clone();
    let val = config2.remove_key("default", "defaultvalues");
    assert_eq!(val, Some(None));
    assert_eq!(config2.get("default", "defaultvalues"), None);
    config2.remove_section("default");
    assert_eq!(config2.get("default", "nope"), None);
    let mut_map = config.get_mut_map();
    mut_map.get_mut("topsecret").unwrap().insert(
        String::from("none string"),
        Some(String::from("None string")),
    );
    assert_eq!(
        mut_map["topsecret"]["none string"].clone().unwrap(),
        "None string"
    );
    mut_map.clear();
    config2.clear();
    assert_eq!(config.get_map_ref(), config2.get_map_ref());

    config.load("tests/test.ini")?;
    config.read_and_append("defaultvalues=somenewvalue".to_owned())?;
    assert_eq!(
        config.get("default", "defaultvalues").unwrap(),
        "somenewvalue"
    );
    assert_eq!(
        config.get("topsecret", "KFC").unwrap(),
        "the secret herb is orega-"
    );

    let mut config3 = config.clone();
    let mut_map = config3.get_mut_map();
    mut_map.clear();
    config3.load("tests/test.ini")?;
    config3.load_and_append("tests/test_more.ini")?;
    assert_eq!(
        config3.get("default", "defaultvalues").unwrap(),
        "overwritten"
    );
    assert_eq!(config3.get("topsecret", "KFC").unwrap(), "redacted");
    // spacing -> indented exists in tests/test.ini, but not tests/test_more.ini
    assert_eq!(config3.get("spacing", "indented").unwrap(), "indented");
    assert!(!config3.getbool("values", "Bool")?.unwrap());

    Ok(())
}

#[test]
#[allow(clippy::approx_constant)]
fn cs() -> Result<(), Box<dyn Error>> {
    let mut config = Ini::new_cs();
    let map = config.load("tests/test.ini")?;
    config.set_comment_symbols(&[';', '#', '!']);
    let inpstring = config.read(
        "defaultvalues=defaultvalues
        [topsecret]
        KFC = the secret herb is orega-
                colon:value after colon
        Empty string =
        None string
        Password=[in-brackets]
        [ spacing ]
            indented=indented
        not indented = not indented             ;testcomment
        !modified comment
        [values]#another comment
        Bool = True
        Boolcoerce = 0
        Int = -31415
        Uint = 31415
        Float = 3.1415"
            .to_owned(),
    )?;
    assert_eq!(map, inpstring);
    config.set("default", "defaultvalues", Some("notdefault".to_owned()));
    assert_eq!(
        config.get("default", "defaultvalues").unwrap(),
        "notdefault"
    );
    config.setstr("default", "defaultvalues", Some("defaultvalues"));
    assert_eq!(
        config.get("default", "defaultvalues").unwrap(),
        "defaultvalues"
    );
    config.setstr("default", "defaultvalues", None);
    config.write("output2.ini")?;
    let map2 = config.clone().load("output2.ini")?;
    assert_eq!(map2, *config.get_map_ref());
    let map3 = config.clone().read(config.writes())?;
    assert_eq!(map2, map3);
    assert_eq!(config.sections().len(), 4);
    assert_eq!(config.get("default", "defaultvalues"), None);
    assert_eq!(
        config.get("topsecret", "KFC").unwrap(),
        "the secret herb is orega-"
    );
    assert_eq!(config.get("topsecret", "Empty string").unwrap(), "");
    assert_eq!(config.get("topsecret", "None string"), None);
    assert_eq!(config.get("spacing", "indented").unwrap(), "indented");
    assert_eq!(
        config.get("spacing", "not indented").unwrap(),
        "not indented"
    );
    assert_eq!(
        config.get("topsecret", "colon").unwrap(),
        "value after colon"
    );
    assert!(config.getbool("values", "Bool")?.unwrap());
    assert!(!config.getboolcoerce("values", "Boolcoerce")?.unwrap());
    assert_eq!(config.getint("values", "Int")?.unwrap(), -31415);
    assert_eq!(config.getuint("values", "Uint")?.unwrap(), 31415);
    assert_eq!(config.getfloat("values", "Float")?.unwrap(), 3.1415);
    assert_eq!(config.getfloat("topsecret", "None string"), Ok(None));
    assert_eq!(
        map["default"]["defaultvalues"].clone().unwrap(),
        "defaultvalues"
    );
    assert_eq!(
        map["topsecret"]["KFC"].clone().unwrap(),
        "the secret herb is orega-"
    );
    assert_eq!(map["topsecret"]["Empty string"].clone().unwrap(), "");
    assert_eq!(map["topsecret"]["None string"], None);
    assert_eq!(map["spacing"]["indented"].clone().unwrap(), "indented");
    assert_eq!(
        map["spacing"]["not indented"].clone().unwrap(),
        "not indented"
    );
    let mut config2 = config.clone();
    let val = config2.remove_key("default", "defaultvalues");
    assert_eq!(val, Some(None));
    assert_eq!(config2.get("default", "defaultvalues"), None);
    config2.remove_section("default");
    assert_eq!(config2.get("default", "nope"), None);
    let mut_map = config.get_mut_map();
    mut_map.get_mut("topsecret").unwrap().insert(
        String::from("none string"),
        Some(String::from("None string")),
    );
    assert_eq!(
        mut_map["topsecret"]["none string"].clone().unwrap(),
        "None string"
    );
    mut_map.clear();
    config2.clear();
    assert_eq!(config.get_map_ref(), config2.get_map_ref());
    Ok(())
}

#[test]
fn ensure_empty_sections_exist() -> Result<(), Box<dyn Error>> {
    const FILE_CONTENTS: &str = "
[basic_section]
basic_option=basic_value
[empty_section]
";

    let mut config = Ini::new();
    config.read(FILE_CONTENTS.to_owned())?;

    assert_eq!(
        HashSet::from_iter(config.sections().into_iter()),
        HashSet::from([String::from("basic_section"), String::from("empty_section")])
    );

    Ok(())
}

#[test]
fn inline_comment_symbols_enabled() -> Result<(), Box<dyn Error>> {
    const FILE_CONTENTS: &str = "
[basic_section]
; basic comment
 ; comment with space
! extra_comment=
basic_option=value
basic_with_comment=value ; Simple comment
basic_with_extra_inline=value ! comment
empty_option=
";

    let mut config = Ini::new();
    config.read(FILE_CONTENTS.to_owned())?;

    assert_eq!(
        config.get("basic_section", "basic_option"),
        Some(String::from("value"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_comment"),
        Some(String::from("value"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_extra_inline"),
        Some(String::from("value ! comment"))
    );
    assert_eq!(
        config.get("basic_section", "! extra_comment"),
        Some(String::from(""))
    );

    assert_eq!(
        config.get("basic_section", "empty_option"),
        Some(String::from(""))
    );

    config.set_inline_comment_symbols(Some(&['!']));

    config.read(FILE_CONTENTS.to_owned())?;

    assert_eq!(
        config.get("basic_section", "basic_option"),
        Some(String::from("value"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_comment"),
        Some(String::from("value ; Simple comment"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_extra_inline"),
        Some(String::from("value"))
    );

    config.set_inline_comment_symbols(Some(&[]));

    config.read(FILE_CONTENTS.to_owned())?;

    assert_eq!(
        config.get("basic_section", "basic_option"),
        Some(String::from("value"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_comment"),
        Some(String::from("value ; Simple comment"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_extra_inline"),
        Some(String::from("value ! comment"))
    );

    Ok(())
}

#[test]
fn inline_comment_symbols_disabled() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;

    const FILE_CONTENTS: &str = "
[basic_section]
; basic comment
 ; comment with space
basic_option=value
basic_with_comment=value ; Simple comment
basic_with_comment_hash=value # Simple comment
basic_with_extra_inline=value ! comment
empty_option=
";

    let mut parser_options = IniDefault::default();
    // true tested in inline_comment_symbols_enabled()
    parser_options.enable_inline_comments = false;

    let mut config = Ini::new_from_defaults(parser_options);
    config.read(FILE_CONTENTS.to_owned())?;

    assert_eq!(
        config.get("basic_section", "basic_with_comment"),
        Some(String::from("value ; Simple comment"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_comment_hash"),
        Some(String::from("value # Simple comment"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_extra_inline"),
        Some(String::from("value ! comment"))
    );
    assert_eq!(
        config.get("basic_section", "empty_option"),
        Some(String::from(""))
    );

    config.set_inline_comment_symbols(Some(&['!']));
    config.read(FILE_CONTENTS.to_owned())?;

    assert_eq!(
        config.get("basic_section", "basic_with_comment"),
        Some(String::from("value ; Simple comment"))
    );
    assert_eq!(
        config.get("basic_section", "basic_with_extra_inline"),
        Some(String::from("value ! comment"))
    );

    Ok(())
}

#[test]
#[allow(clippy::approx_constant)]
fn test_cascade_defaults() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;

    const FILE_CONTENTS: &str = "
[DEFAULT]
fallback_str = fallback value
fallback_bool = true
fallback_bool_c = 1
fallback_int = -42
fallback_uint = 42
fallback_float = 3.1415

[fallback_section]
normal = section value
other_bool = false
other_int = -7
other_uint = 7
other_float = 1.1

[override_section]
other_key = some other value
fallback_str = non-fallback value
fallback_bool = false
fallback_bool_c = 0
fallback_int = -1
fallback_uint = 1
fallback_float = -1.1
";

    let mut parser_options = IniDefault::default();
    // true tested in inline_comment_symbols_enabled()
    parser_options.cascade_defaults = true;

    let mut config = Ini::new_from_defaults(parser_options);
    config.read(FILE_CONTENTS.to_owned())?;

    assert!(config.defaults().cascade_defaults);
    // test string values and basics
    assert_eq!(
        config.get("default", "fallback_str"),
        Some(String::from("fallback value"))
    );
    assert_eq!(
        config.get("fallback_section", "normal"),
        Some(String::from("section value"))
    );
    assert_eq!(
        config.get("fallback_section", "fallback_str"),
        Some(String::from("fallback value"))
    );
    assert_eq!(
        config.get("override_section", "fallback_str"),
        Some(String::from("non-fallback value"))
    );
    assert_eq!(
        config.get("override_section", "other_key"),
        Some(String::from("some other value"))
    );

    // test bool parsing with fallback
    assert_eq!(config.getbool("default", "fallback_bool"), Ok(Some(true)));
    assert_eq!(
        config.getbool("fallback_section", "fallback_bool"),
        Ok(Some(true))
    );
    assert_eq!(
        config.getbool("fallback_section", "other_bool"),
        Ok(Some(false))
    );
    assert_eq!(
        config.getbool("override_section", "fallback_bool"),
        Ok(Some(false))
    );
    assert_eq!(
        config.getboolcoerce("default", "fallback_bool_c"),
        Ok(Some(true))
    );
    assert_eq!(
        config.getboolcoerce("fallback_section", "fallback_bool_c"),
        Ok(Some(true))
    );
    assert_eq!(
        config.getboolcoerce("override_section", "fallback_bool_c"),
        Ok(Some(false))
    );

    // test the getint and getuint fallbacks
    assert_eq!(config.getint("default", "fallback_int"), Ok(Some(-42)));
    assert_eq!(
        config.getint("fallback_section", "fallback_int"),
        Ok(Some(-42))
    );
    assert_eq!(config.getint("fallback_section", "other_int"), Ok(Some(-7)));
    assert_eq!(
        config.getint("override_section", "fallback_int"),
        Ok(Some(-1))
    );
    assert_eq!(config.getuint("default", "fallback_uint"), Ok(Some(42)));
    assert_eq!(
        config.getuint("fallback_section", "fallback_uint"),
        Ok(Some(42))
    );
    assert_eq!(
        config.getuint("fallback_section", "other_uint"),
        Ok(Some(7))
    );
    assert_eq!(
        config.getuint("override_section", "fallback_uint"),
        Ok(Some(1))
    );

    // test the float fallback
    assert_eq!(
        config.getfloat("default", "fallback_float"),
        Ok(Some(3.1415))
    );
    assert_eq!(
        config.getfloat("fallback_section", "fallback_float"),
        Ok(Some(3.1415))
    );
    assert_eq!(
        config.getfloat("fallback_section", "other_float"),
        Ok(Some(1.1))
    );
    assert_eq!(
        config.getfloat("override_section", "fallback_float"),
        Ok(Some(-1.1))
    );

    // and finally, one last set of tests with cascade_defaults disabled to
    // ensure backwards compatibility
    config.set_cascade_defaults(false);
    assert_eq!(config.get("fallback_section", "fallback_str"), None);
    assert_eq!(
        config.getbool("fallback_section", "fallback_bool"),
        Ok(None)
    );
    assert_eq!(
        config.getboolcoerce("fallback_section", "fallback_bool"),
        Ok(None)
    );
    assert_eq!(config.getint("fallback_section", "fallback_int"), Ok(None));
    assert_eq!(
        config.getuint("fallback_section", "fallback_uint"),
        Ok(None)
    );
    assert_eq!(
        config.getfloat("fallback_section", "fallback_float"),
        Ok(None)
    );

    Ok(())
}

#[test]
#[cfg(feature = "indexmap")]
fn sort_on_write() -> Result<(), Box<dyn Error>> {
    let mut config = Ini::new_cs();
    config.load("tests/test.ini")?;

    assert_eq!(
        config.writes(),
        "defaultvalues=defaultvalues
[topsecret]
KFC=the secret herb is orega-
colon=value after colon
Empty string=
None string
Password=[in-brackets]
[spacing]
indented=indented
not indented=not indented
[values]
Bool=True
Boolcoerce=0
Int=-31415
Uint=31415
Float=3.1415
"
    );

    Ok(())
}

#[test]
#[cfg(feature = "indexmap")]
fn pretty_writes_result_is_formatted_correctly() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;

    const OUT_FILE_CONTENTS: &str = "defaultvalues=defaultvalues
[topsecret]
KFC=the secret herb is orega-
Empty string=
None string
Password=[in-brackets]
[Section]
Key1: Value1
Key2: this is a haiku
    spread across separate lines
    a single value
Key3: another value
";

    let mut ini_defaults = IniDefault::default();
    ini_defaults.case_sensitive = true;
    ini_defaults.multiline = true;
    let mut config = Ini::new_from_defaults(ini_defaults);
    config.read(OUT_FILE_CONTENTS.to_owned())?;

    let mut write_options = WriteOptions::default();
    write_options.space_around_delimiters = true;
    write_options.multiline_line_indentation = 2;
    write_options.blank_lines_between_sections = 1;
    assert_eq!(
        config.pretty_writes(&write_options),
        "defaultvalues = defaultvalues

[topsecret]
KFC = the secret herb is orega-
Empty string =
None string
Password = [in-brackets]

[Section]
Key1 = Value1
Key2 = this is a haiku
  spread across separate lines
  a single value
Key3 = another value
"
    );

    Ok(())
}

#[test]
#[cfg(feature = "indexmap")]
fn pretty_writes_blank_lines_with_late_default_section() -> Result<(), Box<dyn Error>> {
    // The default section is written first even when it appears
    // after other sections in the file. Blank lines must separate
    // every pair of written sections exactly once.
    let mut config = Ini::new();
    config.read(
        "[first]
a=1
[default]
b=2
[second]
c=3
"
        .to_owned(),
    )?;

    let mut write_options = WriteOptions::default();
    write_options.blank_lines_between_sections = 1;
    assert_eq!(
        config.pretty_writes(&write_options),
        "b=2\n\n[first]\na=1\n\n[second]\nc=3\n"
    );

    Ok(())
}

#[test]
#[cfg(feature = "indexmap")]
fn pretty_writes_no_blank_line_after_empty_default_section() -> Result<(), Box<dyn Error>> {
    // An empty default section writes nothing, so there is nothing
    // to separate the first section from.
    let mut config = Ini::new();
    config.read("[default]\n[first]\na=1\n".to_owned())?;
    assert!(config.sections().contains(&"default".to_owned()));

    let mut write_options = WriteOptions::default();
    write_options.blank_lines_between_sections = 1;
    assert_eq!(config.pretty_writes(&write_options), "[first]\na=1\n");

    Ok(())
}

#[test]
#[cfg(feature = "indexmap")]
#[cfg(feature = "tokio")]
fn pretty_write_result_is_formatted_correctly() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;

    const OUT_FILE_CONTENTS: &str = "defaultvalues=defaultvalues
[topsecret]
KFC=the secret herb is orega-
Empty string=
None string
Password=[in-brackets]
[Section]
Key1: Value1
Key2: this is a haiku
    spread across separate lines
    a single value
Key3: another value
";

    let mut ini_defaults = IniDefault::default();
    ini_defaults.case_sensitive = true;
    ini_defaults.multiline = true;
    let mut config = Ini::new_from_defaults(ini_defaults);
    config.read(OUT_FILE_CONTENTS.to_owned())?;

    let mut write_options = WriteOptions::default();
    write_options.space_around_delimiters = true;
    write_options.multiline_line_indentation = 2;
    write_options.blank_lines_between_sections = 1;
    config.pretty_write("pretty_output.ini", &write_options)?;

    let file_contents = std::fs::read_to_string("pretty_output.ini")?;
    assert_eq!(
        file_contents,
        "defaultvalues = defaultvalues

[topsecret]
KFC = the secret herb is orega-
Empty string =
None string
Password = [in-brackets]

[Section]
Key1 = Value1
Key2 = this is a haiku
  spread across separate lines
  a single value
Key3 = another value
"
    );

    Ok(())
}

#[tokio::test]
#[cfg(feature = "indexmap")]
#[cfg(feature = "tokio")]
async fn async_pretty_print_result_is_formatted_correctly() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;

    const OUT_FILE_CONTENTS: &str = "defaultvalues=defaultvalues
[topsecret]
KFC=the secret herb is orega-
Empty string=
None string
Password=[in-brackets]
[Section]
Key1: Value1
Key2: this is a haiku
    spread across separate lines
    a single value
Key3: another value
";

    let mut ini_defaults = IniDefault::default();
    ini_defaults.case_sensitive = true;
    ini_defaults.multiline = true;
    let mut config = Ini::new_from_defaults(ini_defaults);
    config.read(OUT_FILE_CONTENTS.to_owned())?;

    let mut write_options = WriteOptions::default();
    write_options.space_around_delimiters = true;
    write_options.multiline_line_indentation = 2;
    write_options.blank_lines_between_sections = 1;
    config
        .pretty_write_async("pretty_output_async.ini", &write_options)
        .await
        .map_err(|e| e.to_string())?;

    let file_contents = std::fs::read_to_string("pretty_output_async.ini")?;
    assert_eq!(
        file_contents,
        "defaultvalues = defaultvalues

[topsecret]
KFC = the secret herb is orega-
Empty string =
None string
Password = [in-brackets]

[Section]
Key1 = Value1
Key2 = this is a haiku
  spread across separate lines
  a single value
Key3 = another value
"
    );

    Ok(())
}

#[tokio::test]
#[cfg(feature = "tokio")]
async fn async_load_write() -> Result<(), Box<dyn Error>> {
    const OUT_FILE_CONTENTS: &str = "defaultvalues=defaultvalues
    [topsecret]
    KFC = the secret herb is orega-
            colon:value after colon
    Empty string =
    None string
    Password=[in-brackets]
    [ spacing ]
        indented=indented
    not indented = not indented             ;testcomment
    !modified comment
    [values]#another comment
    Bool = True
    Boolcoerce = 0
    Int = -31415
    Uint = 31415
    Float = 3.1415";

    let mut config = Ini::new();
    config.read(OUT_FILE_CONTENTS.to_owned())?;
    config.write("output_sync.ini")?;

    let mut config_async = Ini::new();
    config_async.read(OUT_FILE_CONTENTS.to_owned())?;
    config_async
        .write_async("output_async.ini")
        .await
        .map_err(|e| e.to_string())?;

    let mut sync_content = Ini::new();
    sync_content.load("output_sync.ini")?;

    let mut async_content = Ini::new();
    async_content.load_async("output_async.ini").await?;

    assert_eq!(sync_content, async_content);

    Ok(())
}

#[tokio::test]
#[cfg(feature = "tokio")]
async fn async_load_and_append() -> Result<(), Box<dyn Error>> {
    let mut sync_content = Ini::new();
    sync_content.load("tests/test.ini")?;
    sync_content.load_and_append("tests/test_more.ini")?;

    let mut async_content = Ini::new();
    async_content.load_async("tests/test.ini").await?;
    async_content
        .load_and_append_async("tests/test_more.ini")
        .await?;

    assert_eq!(sync_content, async_content);

    Ok(())
}

#[test]
#[cfg(feature = "indexmap")]
fn multiline_off() -> Result<(), Box<dyn Error>> {
    let mut config = Ini::new_cs();
    config.load("tests/test_multiline.ini")?;

    let map = config.get_map_ref();

    let section = map.get("Section").unwrap();

    assert_eq!(config.get("Section", "Key1").unwrap(), "Value1");
    assert_eq!(config.get("Section", "Key2").unwrap(), "Value Two");
    assert_eq!(config.get("Section", "Key3").unwrap(), "this is a haiku");
    assert!(section.contains_key("spread across separate lines"));
    assert!(section.contains_key("a single value"));

    assert_eq!(config.get("Section", "Key4").unwrap(), "Four");

    assert_eq!(
        config.writes(),
        "[Section]
Key1=Value1
Key2=Value Two
Key3=this is a haiku
spread across separate lines
a single value
Key4=Four
"
    );

    Ok(())
}

#[test]
#[cfg(feature = "indexmap")]
fn multiline_on() -> Result<(), Box<dyn Error>> {
    let mut config = Ini::new_cs();
    config.set_multiline(true);
    config.load("tests/test_multiline.ini")?;

    assert_eq!(config.get("Section", "Key1").unwrap(), "Value1");
    assert_eq!(config.get("Section", "Key2").unwrap(), "Value Two");
    assert_eq!(
        config.get("Section", "Key3").unwrap(),
        "this is a haiku\nspread across separate lines\n\na single value"
    );
    assert_eq!(config.get("Section", "Key4").unwrap(), "Four");

    assert_eq!(
        config.writes(),
        "[Section]
Key1=Value1
Key2=Value Two
Key3=this is a haiku
    spread across separate lines

    a single value
Key4=Four
"
    );

    Ok(())
}

#[test]
#[cfg(feature = "serde")]
fn serde_roundtrip() -> Result<(), Box<dyn Error>> {
    // 1. Load original from file
    let mut original = Ini::new();
    let map1 = original.load("tests/test.ini")?;

    // 2. Serialize to JSON
    let json = serde_json::to_string(&original)?;

    // 3. Deserialize back
    let deserialized: Ini = serde_json::from_str(&json)?;
    let map2 = deserialized
        .get_map()
        .expect("deserialized map should be non-empty");

    // 4a. Quick equality check on the entire map
    assert_eq!(map1, map2, "entire maps must match");

    // 4b. Cross-check every section, key, and value
    for (section, secmap) in &map1 {
        // Ensure section exists
        let sec2 = map2
            .get(section)
            .unwrap_or_else(|| panic!("section `{}` missing", section));
        for (key, val1) in secmap {
            let val2 = sec2
                .get(key)
                .unwrap_or_else(|| panic!("key `{}` missing in section `{}`", key, section));
            assert_eq!(
                val1, val2,
                "mismatch at [{}] {}: {:?} != {:?}",
                section, key, val1, val2
            );
        }
    }

    Ok(())
}

#[test]
#[cfg(all(feature = "serde", feature = "indexmap"))]
fn serde_indexmap_roundtrip() -> Result<(), Box<dyn Error>> {
    // Same as above but with IndexMap ordering preserved
    let mut original = Ini::new();
    let map1 = original.load("tests/test.ini")?;

    let json = serde_json::to_string(&original)?;
    let deserialized: Ini = serde_json::from_str(&json)?;
    let map2 = deserialized
        .get_map()
        .expect("deserialized map should be non-empty");

    // Because IndexMap preserves insertion order, we still use equality
    assert_eq!(
        map1, map2,
        "IndexMap-backed maps must match in content and order"
    );
    Ok(())
}

#[test]
#[cfg(feature = "serde")]
fn serde_multiline_roundtrip() -> Result<(), Box<dyn Error>> {
    // 1. Build a case-sensitive Ini with multiline enabled
    let mut orig = Ini::new();
    orig.set_multiline(true);

    // 2. Load the multiline fixture
    let map1 = orig.load("tests/test_multiline.ini")?;
    // 3. Capture the Key3 value before Serde
    let before = orig.get("Section", "Key3").unwrap();

    // 4. Serialize to JSON and back
    let json = serde_json::to_string(&orig)?;
    let mut deser: Ini = serde_json::from_str(&json)?;

    // 5. Re-enable multiline on the deserialized Ini
    deser.set_multiline(true);
    let after = deser.get("Section", "Key3").unwrap();

    // 6. The entire map should match and Key3 must survive intact
    let map2 = deser.get_map().unwrap();
    assert_eq!(map1, map2);
    assert_eq!(after, before);

    Ok(())
}

#[test]
#[cfg(feature = "serde")]
fn serde_case_sensitive_roundtrip() -> Result<(), Box<dyn Error>> {
    // 1. Load in case-sensitive mode
    let mut orig = Ini::new_cs();
    orig.load("tests/test.ini")?;
    // 2. Check that mixed-case keys work, lowercase doesn't
    let v1 = orig.get("default", "defaultvalues").unwrap();
    assert!(orig.get("default", "DefaultValues").is_none());

    // 3. Serde round-trip
    let json = serde_json::to_string(&orig)?;
    let deser_plain: Ini = serde_json::from_str(&json)?;
    let map2 = deser_plain.get_map().unwrap();

    // 4. Reconstruct a case-sensitive Ini and inject the map
    let mut deser_cs = Ini::new_cs();
    *deser_cs.get_mut_map() = map2;

    // 5. Assert the exact-case key still exists and lowercase still fails
    let v2 = deser_cs.get("default", "defaultvalues").unwrap();
    assert_eq!(v2, v1);
    assert!(deser_cs.get("default", "DefaultValues").is_none());

    Ok(())
}

#[test]
fn multibyte_delimiter_does_not_panic() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;

    // A multi-byte delimiter must not split on a non-char boundary.
    let mut defaults = IniDefault::default();
    defaults.delimiters = vec!['\u{00a7}']; // section sign, 2 bytes in UTF-8

    let mut config = Ini::new_from_defaults(defaults);
    config.read(String::from("[s]\nkey\u{00a7}value\n"))?;

    assert_eq!(config.get("s", "key"), Some(String::from("value")));
    Ok(())
}

#[test]
fn default_ini_parses_like_new() -> Result<(), Box<dyn Error>> {
    let mut config = Ini::default();
    config.read(String::from("[S]\nKey = value ; note"))?;
    assert_eq!(config.get("s", "key"), Some(String::from("value")));
    Ok(())
}

#[test]
fn load_defaults_applies_every_field() {
    use configparser::ini::IniDefault;

    let mut defaults = IniDefault::default();
    defaults.multiline = true;
    defaults.enable_inline_comments = false;
    defaults.cascade_defaults = true;

    let mut config = Ini::new();
    config.load_defaults(defaults.clone());
    assert_eq!(config.defaults(), defaults);
}

#[test]
fn multiline_continuation_rules() -> Result<(), Box<dyn Error>> {
    let mut config = Ini::new();
    config.set_multiline(true);
    config.read(String::from(
        "[a]
    key = line one
        line two
    next = value

[b]
    other = value",
    ))?;

    assert_eq!(
        config.get("a", "key"),
        Some(String::from("line one\nline two"))
    );
    assert_eq!(config.get("a", "next"), Some(String::from("value")));
    assert_eq!(config.get("b", "other"), Some(String::from("value")));
    Ok(())
}

#[test]
fn bool_getters_reject_unknown_values() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;
    use std::collections::HashMap;

    let mut defaults = IniDefault::default();
    defaults.boolean_values = HashMap::from([(true, vec![String::from("aye")])]);

    let mut config = Ini::new_from_defaults(defaults);
    config.read(String::from("[s]\nyes = AYE\nno = nay"))?;
    assert_eq!(config.getboolcoerce("s", "yes")?, Some(true));
    assert!(config.getboolcoerce("s", "no").is_err());
    assert!(config.getbool("s", "yes").is_err());
    Ok(())
}

#[test]
fn uppercase_default_section_is_casefolded() -> Result<(), Box<dyn Error>> {
    use configparser::ini::IniDefault;

    const INPUT: &str = "top = 1\n[DEFAULT]\nn = 5\n[s]\nk = v";

    let mut defaults = IniDefault::default();
    defaults.default_section = String::from("DEFAULT");
    defaults.cascade_defaults = true;

    let mut via_setter = Ini::new();
    via_setter.set_default_section("DEFAULT");
    via_setter.set_cascade_defaults(true);

    let mut via_load = Ini::new();
    via_load.load_defaults(defaults.clone());

    for mut config in [
        via_setter,
        via_load,
        Ini::new_from_defaults(defaults.clone()),
    ] {
        config.read(String::from(INPUT))?;
        assert_eq!(config.sections().len(), 2);
        assert_eq!(config.get("s", "top"), Some(String::from("1")));
        assert_eq!(config.get("s", "n"), Some(String::from("5")));
        assert_eq!(config.getint("s", "n"), Ok(Some(5)));
        // a miss used to recurse until the stack overflowed
        assert_eq!(config.getint("s", "missing"), Ok(None));
        assert_eq!(config.getuint("s", "missing"), Ok(None));
        assert_eq!(config.getfloat("s", "missing"), Ok(None));
        assert_eq!(config.getbool("s", "missing"), Ok(None));
        assert_eq!(config.getboolcoerce("s", "missing"), Ok(None));
        assert!(!config.writes().contains("[default]"));
    }

    // case-sensitive keeps the name as given, even when loaded over a case-insensitive Ini
    defaults.case_sensitive = true;
    let mut cs = Ini::new();
    cs.load_defaults(defaults.clone());
    cs.read(String::from(INPUT))?;
    assert_eq!(cs.defaults(), defaults);
    assert_eq!(cs.sections().len(), 2);
    assert_eq!(cs.get("s", "n"), Some(String::from("5")));

    Ok(())
}
