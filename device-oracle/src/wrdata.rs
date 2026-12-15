//! Reader for the ASCII tables ngspice's `wrdata` writes with
//! `set wr_singlescale`: the scale in the first column, then one column per
//! real vector and two (real, imaginary) per complex one.

/// Parse a `wrdata` file into rows of floats.
pub fn parse_wrdata(text: &str) -> Result<Vec<Vec<f64>>, String> {
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut row = Vec::with_capacity(8);
        for token in line.split_whitespace() {
            let value: f64 = token
                .parse()
                .map_err(|_| format!("line {}: {token:?} is not a finite number", number + 1))?;
            if !value.is_finite() {
                return Err(format!(
                    "line {}: {token:?} is not a finite number",
                    number + 1
                ));
            }
            row.push(value);
        }
        if let Some(first) = rows.first() {
            if row.len() != first.len() {
                return Err(format!(
                    "line {} has {} columns, line 1 has {}",
                    number + 1,
                    row.len(),
                    first.len()
                ));
            }
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return Err("the wrdata file is empty".to_string());
    }
    Ok(rows)
}

/// Drop the leading scale column and check the width.
pub fn without_scale(rows: &[Vec<f64>], expected_columns: usize) -> Result<&[f64], String> {
    let row = rows.last().ok_or_else(|| "no data rows".to_string())?;
    let values = &row[1..];
    if values.len() != expected_columns {
        return Err(format!(
            "expected {expected_columns} data columns after the scale, found {}",
            values.len()
        ));
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numbers_and_skips_blank_lines() {
        let rows = parse_wrdata(" 1e3 0.5 -1 2e-09\n\n 1e4 0.25 -2 4e-09 \n").unwrap();
        assert_eq!(
            rows,
            vec![vec![1e3, 0.5, -1.0, 2e-9], vec![1e4, 0.25, -2.0, 4e-9]]
        );
    }

    #[test]
    fn rejects_ragged_or_non_numeric_rows() {
        assert!(parse_wrdata("1 2\n1 2 3\n").is_err());
        assert!(parse_wrdata("1 nan\n").is_err());
        assert!(parse_wrdata("").is_err());
    }

    #[test]
    fn without_scale_checks_the_width() {
        let rows = vec![vec![0.0, 1.0, 2.0, 3.0]];
        assert_eq!(without_scale(&rows, 3).unwrap(), &[1.0, 2.0, 3.0]);
        assert!(without_scale(&rows, 4).is_err());
    }
}
