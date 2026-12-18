use anyhow::{Result, ensure};
use rusqlite::{Connection, ffi};
use std::{ffi::c_void, marker::PhantomData, mem::MaybeUninit, ptr};

/// The lexical locator must use the same SQLite tokenizer that created the postings.
pub(super) struct Tokenizer<'db> {
    api: ffi::fts5_tokenizer,
    instance: *mut ffi::Fts5Tokenizer,
    _db: PhantomData<&'db Connection>,
}
impl<'db> Tokenizer<'db> {
    pub fn new(db: &'db Connection) -> Result<Self> {
        let mut api: *mut ffi::fts5_api = ptr::null_mut();
        let mut stmt = ptr::null_mut();
        // SQLite's documented fts5(?) pointer exchange keeps the API valid for db's lifetime.
        unsafe {
            ensure!(
                ffi::sqlite3_prepare_v2(
                    db.handle(),
                    c"SELECT fts5(?1)".as_ptr(),
                    -1,
                    &mut stmt,
                    ptr::null_mut()
                ) == ffi::SQLITE_OK,
                "FTS5 API unavailable"
            );
            let bound = ffi::sqlite3_bind_pointer(
                stmt,
                1,
                (&mut api as *mut *mut ffi::fts5_api).cast(),
                c"fts5_api_ptr".as_ptr(),
                None,
            );
            let rc = ffi::sqlite3_step(stmt);
            ffi::sqlite3_finalize(stmt);
            ensure!(
                bound == ffi::SQLITE_OK && rc == ffi::SQLITE_ROW && !api.is_null(),
                "FTS5 tokenizer API unavailable"
            );
            let mut user = ptr::null_mut();
            let mut table = MaybeUninit::<ffi::fts5_tokenizer>::uninit();
            ensure!(
                (*api).xFindTokenizer.unwrap()(
                    api,
                    c"unicode61".as_ptr(),
                    &mut user,
                    table.as_mut_ptr()
                ) == ffi::SQLITE_OK,
                "unicode61 tokenizer unavailable"
            );
            let table = table.assume_init();
            let mut instance = ptr::null_mut();
            ensure!(
                table.xCreate.unwrap()(user, ptr::null_mut(), 0, &mut instance) == ffi::SQLITE_OK,
                "could not initialize unicode61"
            );
            Ok(Self {
                api: table,
                instance,
                _db: PhantomData,
            })
        }
    }
    pub fn scan(&self, text: &str, mut visit: impl FnMut(&str, usize, usize)) -> Result<()> {
        unsafe extern "C" fn collect(
            ctx: *mut c_void,
            _flags: i32,
            token: *const std::ffi::c_char,
            n: i32,
            start: i32,
            end: i32,
        ) -> i32 {
            // SQLite provides UTF-8 normalized tokens and byte offsets into the supplied source.
            let callback = unsafe { &mut *ctx.cast::<&mut dyn FnMut(&str, usize, usize)>() };
            let token = unsafe { std::slice::from_raw_parts(token.cast::<u8>(), n as usize) };
            let Ok(value) = std::str::from_utf8(token) else {
                return ffi::SQLITE_ERROR;
            };
            callback(value, start as usize, end as usize);
            ffi::SQLITE_OK
        }
        let mut callback: &mut dyn FnMut(&str, usize, usize) = &mut visit;
        let rc = unsafe {
            self.api.xTokenize.unwrap()(
                self.instance,
                (&mut callback as *mut &mut dyn FnMut(&str, usize, usize)).cast(),
                ffi::FTS5_TOKENIZE_DOCUMENT,
                text.as_ptr().cast(),
                text.len().try_into()?,
                Some(collect),
            )
        };
        ensure!(rc == ffi::SQLITE_OK, "unicode61 tokenization failed");
        Ok(())
    }
}
impl Drop for Tokenizer<'_> {
    fn drop(&mut self) {
        unsafe { self.api.xDelete.unwrap()(self.instance) }
    }
}
