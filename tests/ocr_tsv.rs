use snipdraft::model::geometry::IntRect;
use snipdraft::ocr::OcrError;
use snipdraft::ocr::tsv::parse_tsv;

const FIXTURE: &str = include_str!("fixtures/tesseract-sample.tsv");

#[test]
fn tsv_words_become_copyable_lines_with_union_bounds() {
    let lines = parse_tsv(FIXTURE).unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].id, 0);
    assert_eq!(lines[0].text, "Hello world");
    assert_eq!(lines[0].bounds, IntRect::new(10, 20, 55, 14).unwrap());
    assert!((lines[0].confidence - 94.75).abs() < 0.001);
    assert_eq!(lines[1].id, 1);
    assert_eq!(lines[1].text, "\"Second,line\" ok");
    assert_eq!(lines[1].words.len(), 2);
}

#[test]
fn deterministic_ids_and_multi_line_order_are_stable() {
    let first = parse_tsv(FIXTURE).unwrap();
    let second = parse_tsv(FIXTURE).unwrap();
    assert_eq!(first, second);
    assert_eq!(
        first.iter().map(|line| line.id).collect::<Vec<_>>(),
        vec![0, 1]
    );
}

#[test]
fn empty_text_and_negative_confidence_rows_are_skipped() {
    let input = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
5\t1\t1\t1\t1\t1\t1\t1\t5\t5\t-1\tignored\n\
5\t1\t1\t1\t1\t2\t1\t1\t5\t5\t90\t\n\
5\t1\t1\t1\t2\t1\t2\t2\t5\t5\t90\tkept\n";
    let lines = parse_tsv(input).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "kept");
}

#[test]
fn malformed_level_five_row_is_an_error() {
    let input = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
5\t1\t1\t1\t1\t1\t1\t1\t5\n";
    assert!(matches!(parse_tsv(input), Err(OcrError::Parse(_))));
}

#[test]
fn tesseract_quotes_and_commas_are_literal_text() {
    let input = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
5\t1\t1\t1\t1\t1\t1\t1\t5\t5\t90\t\"a,b\"\n\
5\t1\t1\t1\t1\t2\t6\t1\t5\t5\t90\t\"\n\
5\t1\t1\t1\t2\t1\t1\t8\t20\t5\t90\tHe\n\
5\t1\t1\t1\t2\t2\t22\t8\t10\t5\t90\tsaid\n\
5\t1\t1\t1\t2\t3\t33\t8\t8\t5\t90\t\"hi\"\n";
    let lines = parse_tsv(input).unwrap();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].text, "\"a,b\" \"");
    assert_eq!(lines[1].text, "He said \"hi\"");
}

#[test]
fn missing_column_is_an_error() {
    assert!(matches!(
        parse_tsv("level\ttext\n5\thello\n"),
        Err(OcrError::Parse(_))
    ));
}

#[test]
fn overflowed_line_bounds_return_parse_error() {
    let input = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
5\t1\t1\t1\t1\t1\t-10\t1\t20\t5\t90\tleft\n\
5\t1\t1\t1\t1\t2\t2147483640\t1\t10\t5\t90\tright\n";
    assert!(matches!(parse_tsv(input), Err(OcrError::Parse(_))));
}
