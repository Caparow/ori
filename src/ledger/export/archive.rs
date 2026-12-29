use crate::error::{ErrorCode, OriError};
use std::{fmt::Display, io};
use zip::{CompressionMethod, write::SimpleFileOptions};

pub(super) fn write_error(error: io::Error) -> OriError {
    OriError::new(
        ErrorCode::Internal,
        format!("Could not write the temporary export file. {error}"),
    )
}

pub(super) fn input_error(error: anyhow::Error, message: impl Display, fix: &str) -> OriError {
    if let Some(internal) = error.downcast_ref::<OriError>()
        && internal.code == ErrorCode::Internal
    {
        return internal.clone();
    }
    OriError::invalid_input(format!("{message} {error:#}"), fix)
}

pub(super) fn options(size: Option<u64>) -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .large_file(size.is_none_or(|len| len >= u64::from(u32::MAX)))
}
