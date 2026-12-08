//! How a VVP96 method spreads its volume over the channels
//! (`lynxer mock --with varied-channels`): work only a head with
//! independent channels can do.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spread {
    /// Less with every column, a dilution series across the plate.
    Columns,
    /// Less with every row.
    Rows,
    /// One channel (0 = A01, row by row) takes half of what the rest take.
    Channel(u8),
}
