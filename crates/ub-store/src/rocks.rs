use rocksdb::{DB, Options, ColumnFamilyDescriptor};
use std::path::Path;

pub struct RocksStore {
    db: DB,
}

const CF_OBJECTS: &str = "objects";
const CF_BLOCKS: &str = "blocks";
const CF_TRANSACTIONS: &str = "transactions";

impl RocksStore {
    pub fn open(path: &Path) -> Result<Self, rocksdb::Error> {
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.create_missing_column_families(true);

        let cfs = vec![
            ColumnFamilyDescriptor::new(CF_OBJECTS, Options::default()),
            ColumnFamilyDescriptor::new(CF_BLOCKS, Options::default()),
            ColumnFamilyDescriptor::new(CF_TRANSACTIONS, Options::default()),
        ];

        let db = DB::open_cf_descriptors(&opts, path, cfs)?;
        Ok(Self { db })
    }

    pub fn get(&self, cf_name: &str, key: &[u8]) -> Result<Option<Vec<u8>>, rocksdb::Error> {
        let cf = self.db.cf_handle(cf_name).expect("CF not found");
        self.db.get_cf(&cf, key)
    }

    pub fn put(&self, cf_name: &str, key: &[u8], value: &[u8]) -> Result<(), rocksdb::Error> {
        let cf = self.db.cf_handle(cf_name).expect("CF not found");
        self.db.put_cf(&cf, key, value)
    }

    pub fn delete(&self, cf_name: &str, key: &[u8]) -> Result<(), rocksdb::Error> {
        let cf = self.db.cf_handle(cf_name).expect("CF not found");
        self.db.delete_cf(&cf, key)
    }
}
