use yamaa_core::{
    mapping_cut::{Cut, Mapping, SelectedValue},
    table::ValueRef,
    text_case::{Case, Delimiters, StringCase},
    text_decimal::StringDecimal,
    text_extract::StringExtract,
    text_position::{Begin, Fields, StringSubstr},
    value::Value,
};

#[test]
fn dictionary_order_and_boundary_ownership() {
    let entries = vec![("Z".into(), Value::Int(9)), ("a".into(), Value::Missing)];
    let mapping = Mapping::new("x".into(), "p".into(), entries.clone(), false, None, None).unwrap();
    assert_eq!(mapping.entries(), entries);
    assert!(!mapping.case_sensitive());
    for right in [false, true] {
        let cut = Cut::new(
            "x".into(),
            "p".into(),
            vec![18.],
            vec!["low".into(), "high".into()],
            right,
            None,
        )
        .unwrap();
        assert_eq!(cut.breaks(), &[18.]);
        assert_eq!(cut.right(), right);
        assert_eq!(
            cut.select(ValueRef::Int(18)).unwrap().value,
            SelectedValue::Label(&cut.labels()[usize::from(!right)])
        );
    }
}

#[test]
fn text_settings_retain_mode_capture_position_and_width() {
    let mode = Case::Proper(Delimiters::new("/ ").unwrap());
    let case = StringCase::new("x".into(), "p".into(), mode, None).unwrap();
    assert_eq!(case.mode(), mode);
    let Case::Proper(set) = case.mode() else {
        unreachable!()
    };
    assert_eq!(set.iter().collect::<String>(), " /");
    let extract =
        StringExtract::new("x".into(), "p".into(), "(.)".into(), "1".into(), None, None).unwrap();
    assert_eq!((extract.pattern(), extract.group()), ("(.)", 1));
    let piece = Fields {
        piece: Some("2"),
        length: Some("10"),
        start: None,
    };
    let start = Fields {
        start: Some("2"),
        length: Some("10"),
        piece: None,
    };
    for (fields, begin) in [
        (piece, Begin::Piece(Some(2))),
        (start, Begin::Start(Some(2))),
    ] {
        let sub = StringSubstr::new("x".into(), "p".into(), fields, None).unwrap();
        assert_eq!((sub.begin(), sub.length()), (begin, Some(10)));
    }
    for (width, expected) in [
        (None, None),
        (Some("8"), Some(Some(8))),
        (Some("18446744073709551616"), Some(None)),
    ] {
        let decimal = StringDecimal::new("x".into(), "p".into(), "2", width, None).unwrap();
        assert_eq!(decimal.decimals(), Some(2));
        assert_eq!(decimal.pad().map(|pad| pad.width()), expected);
    }
}

#[test]
fn verification_pattern_preserves_the_original_spelling() {
    let source = r"^([MFU])\d$";
    let pattern = yamaa_core::portable_regex::Pattern::compile(source).unwrap();
    assert_eq!(pattern.source(), source);
    assert_eq!(pattern.group_count(), 1);
}
