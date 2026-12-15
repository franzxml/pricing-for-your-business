use laravel::numeric::Decimal;

pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}
impl Table {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let text = std::str::from_utf8(bytes)
            .map_err(|_| "CSV harus menggunakan UTF-8.")?
            .trim_start_matches('\u{feff}');
        let first = text.lines().next().unwrap_or("");
        let delimiter = if first.matches(';').count() > first.matches(',').count() {
            b';'
        } else {
            b','
        };
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .flexible(true)
            .has_headers(false)
            .from_reader(text.as_bytes());
        let mut rows = Vec::new();
        for record in reader.records() {
            let record = record.map_err(|_| "Format CSV tidak valid.")?;
            if record.iter().all(|cell| cell.trim().is_empty()) {
                continue;
            }
            rows.push(record.iter().map(str::to_owned).collect::<Vec<_>>());
            if rows.len() > 1001 {
                return Err("Batas impor maksimal 1.000 baris data.".into());
            }
        }
        if rows.len() < 2 {
            return Err("Berkas kosong atau tidak memiliki baris data.".into());
        }
        let headers = rows.remove(0).into_iter().map(|s| s.trim().to_lowercase()).collect();
        Ok(Self { headers, rows })
    }
    pub fn column(&self, names: &[&str], fallback: usize) -> usize {
        names
            .iter()
            .find_map(|name| self.headers.iter().position(|header| header == name))
            .unwrap_or(fallback)
    }
}
pub fn clean(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}
pub fn money(value: &str) -> Option<Decimal> {
    let mut raw = value.trim().replace("Rp", "").replace("rp", "").replace(' ', "");
    if raw.contains(',') && raw.contains('.') {
        raw = raw.replace('.', "").replace(',', ".");
    } else if raw.contains(',') {
        raw = raw.replace(',', ".");
    } else if raw.contains('.') {
        let parts: Vec<&str> = raw.split('.').collect();
        if parts.len() > 1
            && (1..=3).contains(&parts[0].len())
            && parts
                .iter()
                .skip(1)
                .all(|part| part.len() == 3 && part.chars().all(|c| c.is_ascii_digit()))
        {
            raw = raw.replace('.', "");
        }
    }
    let value = raw.parse::<Decimal>().ok()?;
    if value < Decimal::from(0) || value > "9999999999.99".parse::<Decimal>().ok()? {
        return None;
    }
    Some(value.round(2))
}
pub fn category_hash(name: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(clean(name).to_lowercase().as_bytes()))
}

pub fn spreadsheet(bytes: &[u8]) -> Result<Table, String> {
    use calamine::{Data, DataType, Reader, Xlsx, open_workbook_from_rs};
    use std::io::Cursor;
    let archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "Berkas XLSX tidak valid.")?;
    if archive.len() > 256 || archive.decompressed_size().is_none_or(|size| size > 32 * 1024 * 1024) {
        return Err("Isi workbook terlalu besar untuk diproses.".into());
    }
    drop(archive);
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).map_err(|_| "Berkas XLSX tidak valid.")?;
    let range = workbook
        .worksheet_range_at(0)
        .ok_or("Workbook tidak memiliki lembar kerja.")?
        .map_err(|_| "Lembar kerja tidak dapat dibaca.")?;
    if range.height() > 1001 || range.width() > 256 {
        return Err("Batas impor maksimal 1.000 baris dan 256 kolom.".into());
    }
    let mut rows: Vec<Vec<String>> = range
        .rows()
        .filter(|row| row.iter().any(|c| !c.is_empty()))
        .map(|row| {
            row.iter()
                .map(|cell| match cell {
                    Data::DateTime(_) | Data::DateTimeIso(_) => cell
                        .as_datetime()
                        .map(|d| d.date().to_string())
                        .unwrap_or_else(|| cell.to_string()),
                    _ => cell.to_string(),
                })
                .collect()
        })
        .collect();
    if rows.len() < 2 {
        return Err("Berkas kosong atau tidak memiliki baris data.".into());
    }
    let headers = rows
        .remove(0)
        .into_iter()
        .map(|s| s.trim().trim_start_matches('\u{feff}').to_lowercase())
        .collect();
    Ok(Table { headers, rows })
}

pub fn date(value: &str) -> Option<laravel::time::civil::Date> {
    use calamine::{Data, DataType};
    let value = value.trim();
    if let Ok(date) = value.parse::<laravel::time::civil::Date>() {
        return Some(date);
    }
    if let Some(prefix) = value.get(..10) {
        if let Ok(date) = prefix.parse::<laravel::time::civil::Date>() {
            return Some(date);
        }
    }
    if let Ok(number) = value.parse::<f64>() {
        if number > 10000.0 {
            return Data::Float(number).as_datetime()?.date().to_string().parse().ok();
        }
    }
    let parts: Vec<&str> = value.split('/').collect();
    if parts.len() == 3 {
        return format!("{}-{:0>2}-{:0>2}", parts[2], parts[1], parts[0]).parse().ok();
    }
    None
}
