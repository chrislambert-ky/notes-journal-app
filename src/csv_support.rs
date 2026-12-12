use std::{collections::HashSet, ops::Range};

#[derive(Debug)]
pub struct CsvField {
    pub value: String,
    range: Range<usize>,
    quoted: bool,
}

#[derive(Debug)]
pub struct CsvDocument {
    pub rows: Vec<Vec<CsvField>>,
}

impl CsvDocument {
    pub fn column_count(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }

    pub fn replace_cell(
        &self,
        source: &mut String,
        row: usize,
        column: usize,
        value: &str,
    ) -> Result<(), String> {
        let fields = self
            .rows
            .get(row)
            .ok_or_else(|| "The CSV row no longer exists.".to_owned())?;
        if column >= self.column_count() {
            return Err("The CSV column no longer exists.".to_owned());
        }
        let Some(field) = fields.get(column) else {
            if !value.is_empty() {
                let position = fields.last().expect("each row has a field").range.end;
                let quoted = value.contains([',', '"', '\r', '\n']);
                let encoded = if quoted {
                    format!("\"{}\"", value.replace('"', "\"\""))
                } else {
                    value.to_owned()
                };
                source.insert_str(
                    position,
                    &format!("{}{encoded}", ",".repeat(column + 1 - fields.len())),
                );
            }
            return Ok(());
        };
        if field.value == value {
            return Ok(());
        }
        let quote = field.quoted
            || (value.is_empty() && fields.len() == 1)
            || value.contains([',', '"', '\r', '\n']);
        let replacement = if quote {
            format!("\"{}\"", value.replace('"', "\"\""))
        } else {
            value.to_owned()
        };
        source.replace_range(field.range.clone(), &replacement);
        Ok(())
    }

    pub fn add_row(&self, source: &mut String) {
        let columns = self.column_count().max(1);
        let empty_row = if columns == 1 {
            "\"\"".to_owned()
        } else {
            ",".repeat(columns - 1)
        };
        let newline = self.line_ending(source);
        if self.rows.is_empty() {
            source.push_str(&empty_row);
        } else if source.ends_with('\n') || source.ends_with('\r') {
            source.push_str(&empty_row);
            source.push_str(newline);
        } else {
            source.push_str(newline);
            source.push_str(&empty_row);
        }
    }

    pub fn add_column(&self, source: &mut String) -> Result<(), String> {
        if self.rows.is_empty() {
            return Err("Add a row before adding a column.".to_owned());
        }
        let columns = self.column_count();
        for row in self.rows.iter().rev() {
            let end = row.last().expect("each row has a field").range.end;
            source.insert_str(end, &",".repeat(columns + 1 - row.len()));
        }
        Ok(())
    }

    pub fn remove_row(&self, source: &mut String, index: usize) -> Result<(), String> {
        let row = self
            .rows
            .get(index)
            .ok_or_else(|| "The CSV row no longer exists.".to_owned())?;
        let first = row.first().expect("each row has a field").range.start;
        let last = row.last().expect("each row has a field").range.end;
        let range = if let Some(next) = self.rows.get(index + 1) {
            first..next[0].range.start
        } else if index > 0 {
            self.rows[index - 1]
                .last()
                .expect("each row has a field")
                .range
                .end..last
        } else {
            first..source.len()
        };
        source.replace_range(range, "");
        Ok(())
    }

    pub fn remove_column(&self, source: &mut String, column: usize) -> Result<(), String> {
        if column >= self.column_count() {
            return Err("The CSV column no longer exists.".to_owned());
        }
        if self.column_count() == 1 {
            return Err("A CSV table must have at least one column.".to_owned());
        }
        for row in self.rows.iter().rev() {
            if column >= row.len() {
                continue;
            }
            if row.len() == 1 {
                source.replace_range(row[0].range.clone(), "\"\"");
            } else if column + 1 < row.len() {
                source.replace_range(row[column].range.start..row[column + 1].range.start, "");
            } else {
                source.replace_range(row[column - 1].range.end..row[column].range.end, "");
            }
        }
        Ok(())
    }

    fn line_ending(&self, source: &str) -> &'static str {
        for pair in self.rows.windows(2) {
            let separator = &source
                [pair[0].last().expect("each row has a field").range.end..pair[1][0].range.start];
            if separator.starts_with("\r\n") {
                return "\r\n";
            }
            if separator.starts_with('\r') {
                return "\r";
            }
            if separator.starts_with('\n') {
                return "\n";
            }
        }
        if source.ends_with("\r\n") {
            "\r\n"
        } else if source.ends_with('\r') {
            "\r"
        } else {
            "\n"
        }
    }

    pub fn visible_rows(
        &self,
        header: bool,
        filter: &str,
        sort: Option<(usize, bool)>,
    ) -> Vec<usize> {
        let filter = filter.to_lowercase();
        let first_data = usize::from(header && !self.rows.is_empty());
        let mut rows: Vec<usize> = (first_data..self.rows.len())
            .filter(|&index| {
                self.rows[index]
                    .iter()
                    .any(|field| field.value.to_lowercase().contains(&filter))
            })
            .collect();
        if let Some((column, descending)) = sort {
            rows.sort_by(|&a, &b| {
                let value = |index: usize| {
                    self.rows[index]
                        .get(column)
                        .map(|field| field.value.to_lowercase())
                        .unwrap_or_default()
                };
                let ordering = value(a).cmp(&value(b));
                if descending {
                    ordering.reverse()
                } else {
                    ordering
                }
            });
        }
        if first_data == 1 {
            rows.insert(0, 0);
        }
        rows
    }
}

pub fn remove_selected(
    source: &mut String,
    rows: &HashSet<usize>,
    columns: &HashSet<usize>,
) -> Result<(), String> {
    let document = parse(source)?;
    if rows.iter().any(|&row| row >= document.rows.len())
        || columns
            .iter()
            .any(|&column| column >= document.column_count())
    {
        return Err("The CSV selection is no longer valid.".to_owned());
    }
    if !columns.is_empty() && columns.len() >= document.column_count() {
        return Err("A CSV table must have at least one column.".to_owned());
    }
    let mut updated = source.clone();
    let mut selected_columns: Vec<_> = columns.iter().copied().collect();
    selected_columns.sort_unstable_by(|a, b| b.cmp(a));
    for column in selected_columns {
        parse(&updated)?.remove_column(&mut updated, column)?;
    }
    let mut selected_rows: Vec<_> = rows.iter().copied().collect();
    selected_rows.sort_unstable_by(|a, b| b.cmp(a));
    for row in selected_rows {
        parse(&updated)?.remove_row(&mut updated, row)?;
    }
    *source = updated;
    Ok(())
}

fn field(source: &str, range: Range<usize>) -> Result<CsvField, String> {
    let raw = &source[range.clone()];
    let quoted = raw.starts_with('"');
    let value = if quoted {
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(false)
            .from_reader(raw.as_bytes());
        reader
            .records()
            .next()
            .ok_or_else(|| "Cannot read quoted CSV field.".to_owned())?
            .map_err(|error| error.to_string())?
            .get(0)
            .ok_or_else(|| "Cannot read quoted CSV field.".to_owned())?
            .to_owned()
    } else {
        raw.to_owned()
    };
    Ok(CsvField {
        value,
        range,
        quoted,
    })
}

pub fn parse(source: &str) -> Result<CsvDocument, String> {
    #[derive(PartialEq)]
    enum State {
        Start,
        Unquoted,
        Quoted,
        Closed,
    }
    let mut state = State::Start;
    let bytes = source.as_bytes();
    let mut index = if source.starts_with('\u{feff}') { 3 } else { 0 };
    let mut field_start = index;
    let mut row = Vec::new();
    let mut rows = Vec::new();
    while index < bytes.len() {
        let ch = bytes[index];
        match state {
            State::Start => match ch {
                b'"' => state = State::Quoted,
                b',' | b'\n' | b'\r' => {}
                _ => state = State::Unquoted,
            },
            State::Unquoted => match ch {
                b',' | b'\n' | b'\r' => {}
                b'"' => return Err("Unexpected quote in an unquoted CSV field.".to_owned()),
                _ => {}
            },
            State::Quoted if ch == b'"' => {
                if bytes.get(index + 1) == Some(&b'"') {
                    index += 1;
                } else {
                    state = State::Closed;
                }
            }
            State::Quoted => {}
            State::Closed => match ch {
                b',' | b'\n' | b'\r' => {}
                _ => return Err("Unexpected character after a quoted CSV field.".to_owned()),
            },
        }
        if state != State::Quoted && matches!(ch, b',' | b'\n' | b'\r') {
            row.push(field(source, field_start..index)?);
            if ch != b',' {
                rows.push(std::mem::take(&mut row));
                if ch == b'\r' && bytes.get(index + 1) == Some(&b'\n') {
                    index += 1;
                }
            }
            field_start = index + 1;
            state = State::Start;
        }
        index += 1;
    }
    if state == State::Quoted {
        return Err("Unclosed quoted CSV field.".to_owned());
    }
    if field_start < source.len() || !row.is_empty() {
        row.push(field(source, field_start..source.len())?);
        rows.push(row);
    }
    Ok(CsvDocument { rows })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_columns_multiline_and_uneven_rows() {
        let document =
            parse("name,value\r\n\"a,b\",\"line 1\nline \"\"2\"\"\"\r\nlast\r\n").unwrap();
        let rows: Vec<Vec<&str>> = document
            .rows
            .iter()
            .map(|row| row.iter().map(|field| field.value.as_str()).collect())
            .collect();
        assert_eq!(
            rows,
            vec![
                vec!["name", "value"],
                vec!["a,b", "line 1\nline \"2\""],
                vec!["last"]
            ]
        );
    }

    #[test]
    fn editing_one_cell_preserves_other_bytes_and_quotes() {
        let mut source = "\u{feff}\"head\",other\r\n\"a,b\",\"keep\"\r\n\n".to_owned();
        let document = parse(&source).unwrap();
        assert_eq!(document.rows.len(), 3);
        document
            .replace_cell(&mut source, 1, 0, "x,\"y\"\nnext")
            .unwrap();
        assert_eq!(
            source,
            "\u{feff}\"head\",other\r\n\"x,\"\"y\"\"\nnext\",\"keep\"\r\n\n"
        );
        let document = parse(&source).unwrap();
        assert_eq!(document.rows[1][0].value, "x,\"y\"\nnext");
        document.replace_cell(&mut source, 1, 1, "plain").unwrap();
        assert!(source.contains("\"plain\""));
    }

    #[test]
    fn row_and_column_operations_preserve_other_fields_and_line_endings() {
        let mut source = "\u{feff}a,b\r\n\"x,y\"\r\n".to_owned();
        parse(&source).unwrap().add_column(&mut source).unwrap();
        assert_eq!(source, "\u{feff}a,b,\r\n\"x,y\",,\r\n");
        parse(&source)
            .unwrap()
            .remove_column(&mut source, 1)
            .unwrap();
        assert_eq!(source, "\u{feff}a,\r\n\"x,y\",\r\n");
        parse(&source).unwrap().add_row(&mut source);
        assert_eq!(source, "\u{feff}a,\r\n\"x,y\",\r\n,\r\n");
        parse(&source).unwrap().remove_row(&mut source, 1).unwrap();
        assert_eq!(source, "\u{feff}a,\r\n,\r\n");
        parse(&source).unwrap().remove_row(&mut source, 1).unwrap();
        assert_eq!(source, "\u{feff}a,\r\n");
    }

    #[test]
    fn edit_missing_cell_extends_only_its_row() {
        let mut source = "a,b,c\nx\n".to_owned();
        parse(&source)
            .unwrap()
            .replace_cell(&mut source, 1, 2, "three")
            .unwrap();
        assert_eq!(source, "a,b,c\nx,,three\n");
    }

    #[test]
    fn clearing_the_last_single_column_cell_keeps_the_row() {
        let mut source = "first\nlast".to_owned();
        parse(&source)
            .unwrap()
            .replace_cell(&mut source, 1, 0, "")
            .unwrap();
        assert_eq!(source, "first\n\"\"");
        let document = parse(&source).unwrap();
        assert_eq!(document.rows.len(), 2);
        assert_eq!(document.rows[1][0].value, "");
    }

    #[test]
    fn filtering_and_sorting_preserve_header_and_source_order() {
        let source = "name,note\nCharlie,yes\nAlice,no\nBob,yes\n";
        let document = parse(source).unwrap();
        assert_eq!(
            document.visible_rows(true, "YES", Some((0, false))),
            vec![0, 3, 1]
        );
        assert_eq!(
            document.visible_rows(true, "", Some((0, true))),
            vec![0, 1, 3, 2]
        );
        assert_eq!(document.visible_rows(false, "", None), vec![0, 1, 2, 3]);
        assert_eq!(source, "name,note\nCharlie,yes\nAlice,no\nBob,yes\n");
    }

    #[test]
    fn reports_invalid_quoting() {
        for text in ["a,\"unclosed", "a,un\"quoted", "a,\"value\"extra"] {
            assert!(parse(text).is_err());
        }
    }

    #[test]
    fn removes_selected_rows_and_columns_atomically() {
        let mut source =
            "\u{feff}head,other,last\r\n\"x,y\",keep,drop\r\nshort\r\nlast,ok,end\r\n".to_owned();
        remove_selected(&mut source, &HashSet::from([1, 3]), &HashSet::from([1, 2])).unwrap();
        assert_eq!(source, "\u{feff}head\r\nshort\r\n");
        let before = source.clone();
        assert!(remove_selected(&mut source, &HashSet::from([0]), &HashSet::from([0])).is_err());
        assert_eq!(source, before);
    }
}
