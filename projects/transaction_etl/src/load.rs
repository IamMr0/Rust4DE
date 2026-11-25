use crate::model::Transaction;

pub fn initialize(connection: &rusqlite::Connection) -> rusqlite::Result<()> {
    connection.execute_batch(include_str!("../sql/schema.sql"))
}

// TODO: Bring forward your completed Week 5 loader.
pub fn load_batch(
    _connection: &mut rusqlite::Connection,
    _records: &[Transaction],
) -> Result<usize, Box<dyn std::error::Error>> {
    Err(std::io::Error::other("Load exercise is not implemented").into())
}
