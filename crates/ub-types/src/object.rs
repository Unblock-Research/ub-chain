use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use crate::{AccountAddress, ObjectID};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Owner {
    AddressOwner(AccountAddress),
    Shared,
    Immutable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObjectData {
    MoveObject {
        type_tag: String,
        bcs_bytes: Vec<u8>,
    },
    Package {
        modules: BTreeMap<String, Vec<u8>>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Object {
    pub id: ObjectID,
    pub owner: Owner,
    pub version: u64,
    pub digest: [u8; 32],
    pub data: ObjectData,
}
