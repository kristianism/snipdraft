//! Tesseract TSV row parsing into grouped OCR lines.

use std::collections::HashMap;

use crate::model::geometry::IntRect;
use crate::ocr::{OcrError, OcrLine, OcrWord};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct LineKey {
    page: i32,
    block: i32,
    paragraph: i32,
    line: i32,
}

/// Parses Tesseract level-5 TSV rows into lines with union bounds and mean confidence.
///
/// # Errors
///
/// Returns [`OcrError::Parse`] when headers/columns are missing, a row has an
/// invalid number, confidence, or bounds, or line aggregation overflows `i32`.
pub fn parse_tsv(input: &str) -> Result<Vec<OcrLine>, OcrError> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .has_headers(true)
        .flexible(true)
        .quoting(false)
        .from_reader(input.as_bytes());
    let headers = reader
        .headers()
        .map_err(|error| OcrError::Parse(error.to_string()))?
        .clone();
    let index = |name: &str| {
        headers
            .iter()
            .position(|header| header == name)
            .ok_or_else(|| OcrError::Parse(format!("missing TSV column {name}")))
    };
    let level = index("level")?;
    let page = index("page_num")?;
    let block = index("block_num")?;
    let paragraph = index("par_num")?;
    let line = index("line_num")?;
    let left = index("left")?;
    let top = index("top")?;
    let width = index("width")?;
    let height = index("height")?;
    let confidence = index("conf")?;
    let text = index("text")?;

    let mut groups: Vec<(LineKey, Vec<OcrWord>)> = Vec::new();
    let mut positions: HashMap<LineKey, usize> = HashMap::new();

    for (row_index, record) in reader.records().enumerate() {
        let record = record.map_err(|error| OcrError::Parse(error.to_string()))?;
        if record.get(level) != Some("5") {
            continue;
        }
        let row_number = row_index + 2;
        let parse_i32 = |field: usize, name: &str| -> Result<i32, OcrError> {
            record
                .get(field)
                .and_then(|value| value.trim().parse().ok())
                .ok_or_else(|| OcrError::Parse(format!("invalid {name} on TSV row {row_number}")))
        };
        let confidence = record
            .get(confidence)
            .and_then(|value| value.trim().parse::<f32>().ok())
            .filter(|value| value.is_finite())
            .ok_or_else(|| OcrError::Parse(format!("invalid conf on TSV row {row_number}")))?;
        if confidence < 0.0 {
            continue;
        }
        let text = record.get(text).unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        let bounds = IntRect::new(
            parse_i32(left, "left")?,
            parse_i32(top, "top")?,
            parse_i32(width, "width")?,
            parse_i32(height, "height")?,
        )
        .map_err(|error| {
            OcrError::Parse(format!("invalid bounds on TSV row {row_number}: {error}"))
        })?;
        let key = LineKey {
            page: parse_i32(page, "page_num")?,
            block: parse_i32(block, "block_num")?,
            paragraph: parse_i32(paragraph, "par_num")?,
            line: parse_i32(line, "line_num")?,
        };
        let word = OcrWord {
            text: text.to_string(),
            bounds,
            confidence,
        };
        if let Some(position) = positions.get(&key).copied() {
            groups[position].1.push(word);
        } else {
            positions.insert(key, groups.len());
            groups.push((key, vec![word]));
        }
    }

    let mut lines = Vec::with_capacity(groups.len());
    for (index, (_, words)) in groups.into_iter().enumerate() {
        let mut min_x = i64::MAX;
        let mut min_y = i64::MAX;
        let mut max_x = i64::MIN;
        let mut max_y = i64::MIN;
        let mut confidence_sum = 0.0_f32;
        for word in &words {
            let left = i64::from(word.bounds.x());
            let top = i64::from(word.bounds.y());
            let right = left + i64::from(word.bounds.width());
            let bottom = top + i64::from(word.bounds.height());
            min_x = min_x.min(left);
            min_y = min_y.min(top);
            max_x = max_x.max(right);
            max_y = max_y.max(bottom);
            confidence_sum += word.confidence;
        }
        let min_x = i32::try_from(min_x)
            .map_err(|_| OcrError::Parse("OCR line left bound overflows i32".to_string()))?;
        let min_y = i32::try_from(min_y)
            .map_err(|_| OcrError::Parse("OCR line top bound overflows i32".to_string()))?;
        let max_x = i32::try_from(max_x)
            .map_err(|_| OcrError::Parse("OCR line right bound overflows i32".to_string()))?;
        let max_y = i32::try_from(max_y)
            .map_err(|_| OcrError::Parse("OCR line bottom bound overflows i32".to_string()))?;
        let width = i64::from(max_x) - i64::from(min_x);
        let height = i64::from(max_y) - i64::from(min_y);
        let bounds = IntRect::new(
            min_x,
            min_y,
            i32::try_from(width).map_err(|_| {
                OcrError::Parse("OCR line width overflow while parsing bounds".to_string())
            })?,
            i32::try_from(height).map_err(|_| {
                OcrError::Parse("OCR line height overflow while parsing bounds".to_string())
            })?,
        )
        .map_err(|error| OcrError::Parse(format!("invalid line bounds: {error}")))?;
        let joined = words
            .iter()
            .map(|word| word.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let id = u64::try_from(index)
            .map_err(|_| OcrError::Parse("OCR line id overflow while parsing".to_string()))?;
        let word_count = u16::try_from(words.len()).map_err(|_| {
            OcrError::Parse("OCR line has too many words while parsing".to_string())
        })?;
        let confidence = confidence_sum / f32::from(word_count);
        lines.push(OcrLine {
            id,
            text: joined,
            bounds,
            confidence,
            words,
        });
    }
    Ok(lines)
}
