use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, MapAccess, Visitor, value::MapAccessDeserializer},
};
use std::{fmt, marker::PhantomData};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(variant_identifier, rename_all = "lowercase")]
pub(crate) enum ExportFormat {
    Summary,
    Handoff,
    Snapshot,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportItem {
    pub(crate) task: String,
    pub(crate) if_revision: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportRequest {
    pub(crate) project: String,
    pub(crate) format: ExportFormat,
    #[serde(deserialize_with = "items")]
    pub(crate) items: Vec<ExportItem>,
}

// Serde also accepts positional arrays for structs. Only accept named JSON fields.
#[derive(Deserialize)]
pub(crate) struct Object<T: DeserializeOwned>(#[serde(deserialize_with = "object")] pub(crate) T);

fn object<'de, T: Deserialize<'de>, D: Deserializer<'de>>(input: D) -> Result<T, D::Error> {
    struct Fields<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Fields<T> {
        type Value = T;

        fn expecting(&self, out: &mut fmt::Formatter) -> fmt::Result {
            out.write_str("an object")
        }

        fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<T, M::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }
    input.deserialize_map(Fields(PhantomData))
}

fn items<'de, D: Deserializer<'de>>(input: D) -> Result<Vec<ExportItem>, D::Error> {
    let items = Vec::<Object<ExportItem>>::deserialize(input)?;
    Ok(items.into_iter().map(|Object(item)| item).collect())
}
