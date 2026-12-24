use eyre::eyre;
use sqlx::sqlite::SqliteArguments;
use sqlx::{Arguments, Encode, Sqlite, Type};

#[derive(Clone, Default)]
pub struct QueryArguments(SqliteArguments);

impl QueryArguments {
    pub fn add<'a, T>(&mut self, arg: T) -> eyre::Result<()>
    where
        T: Encode<'a, Sqlite> + Type<Sqlite> + 'a,
    {
        self.0.add(arg).map_err(|e| eyre!(e))
    }

    pub fn into_inner(self) -> SqliteArguments {
        self.0
    }
}
