use ub_types::{Object, ObjectID, UbError};
use crate::RocksStore;

pub trait ObjectStore {
    fn get_object(&self, id: &ObjectID) -> Result<Option<Object>, UbError>;
    fn put_object(&self, obj: &Object) -> Result<(), UbError>;
    fn delete_object(&self, id: &ObjectID) -> Result<(), UbError>;
}

pub struct RocksObjectStore {
    store: RocksStore,
}

impl RocksObjectStore {
    pub fn new(store: RocksStore) -> Self {
        Self { store }
    }
}

impl ObjectStore for RocksObjectStore {
    fn get_object(&self, id: &ObjectID) -> Result<Option<Object>, UbError> {
        match self.store.get("objects", &id.0) {
            Ok(Some(bytes)) => {
                let obj: Object = serde_json::from_slice(&bytes)
                    .map_err(|e| UbError::Serialization(e.to_string()))?;
                Ok(Some(obj))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(UbError::Storage(e.to_string())),
        }
    }

    fn put_object(&self, obj: &Object) -> Result<(), UbError> {
        let bytes = serde_json::to_vec(obj)
            .map_err(|e| UbError::Serialization(e.to_string()))?;
        self.store.put("objects", &obj.id.0, &bytes)
            .map_err(|e| UbError::Storage(e.to_string()))
    }

    fn delete_object(&self, id: &ObjectID) -> Result<(), UbError> {
        self.store.delete("objects", &id.0)
            .map_err(|e| UbError::Storage(e.to_string()))
    }
}
