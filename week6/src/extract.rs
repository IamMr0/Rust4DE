use crate::model::RawTransaction;

// A reader helper for your pipeline; consume records incrementally in run().
pub fn open_csv(path: &std::path::Path) -> Result<csv::Reader<std::fs::File>, csv::Error> {
    csv::Reader::from_path(path)
}

// TODO: Add required-header checks. Empty/missing/extra headers follow your documented policy.
pub fn preview_count(path: &std::path::Path) -> Result<usize, Box<dyn std::error::Error>> {
    let mut reader = open_csv(path)?;
    let mut count = 0;
    for raw in reader.deserialize::<RawTransaction>() {
        let _raw = raw?;
        count += 1;
    }
    Ok(count)
}
