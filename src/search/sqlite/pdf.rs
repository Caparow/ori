use super::{Digest, Result, Sha256};
use hayro_interpret::{
    BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image, ImageDrawProps,
    InterpreterCache, InterpreterSettings, SoftMask,
    font::{Glyph, GlyphRun},
    hayro_cmap::{BfString, WritingMode},
    hayro_syntax::Pdf,
    interpret_page,
    kurbo::{Affine, BezPath, Point, Rect},
};
use std::{
    fs::File,
    hash::{DefaultHasher, Hash, Hasher},
    io::{BufWriter, Write},
    sync::Arc,
};

pub(super) struct Text {
    pub length: usize,
    pub pages: Vec<usize>,
    pub spool: String,
    pub staged: Option<File>,
    pub has_text: bool,
}
struct Writer {
    file: BufWriter<File>,
    hash: Sha256,
    len: usize,
    has_text: bool,
    last_space: bool,
}
impl Writer {
    fn push(&mut self, s: &str) -> std::io::Result<()> {
        if s.is_empty() {
            return Ok(());
        }
        self.file.write_all(s.as_bytes())?;
        self.hash.update(s.as_bytes());
        self.len += s.len();
        self.has_text |= !s.trim().is_empty();
        self.last_space = s.ends_with(char::is_whitespace);
        Ok(())
    }
}

struct Page<'a> {
    writer: &'a mut Writer,
    previous: Option<(Affine, f64)>,
    fill: Option<u64>,
    error: Option<std::io::Error>,
}

impl Page<'_> {
    fn run(
        &mut self,
        run: &GlyphRun<'_, '_>,
        props: DrawProps<'_>,
        mode: &DrawMode,
    ) -> std::io::Result<()> {
        // The interpreter paints fill-and-stroke text twice using the same positioned run.
        let mut fingerprint = DefaultHasher::new();
        for g in run.glyphs() {
            g.char_code().hash(&mut fingerprint);
            (props.transform * g.transform())
                .as_coeffs()
                .map(f64::to_bits)
                .hash(&mut fingerprint);
        }
        let signature = fingerprint.finish();
        let previous_fill = self.fill.take();
        if matches!(mode, DrawMode::Stroke(_)) && previous_fill == Some(signature) {
            return Ok(());
        }
        if matches!(mode, DrawMode::Fill(_)) {
            self.fill = Some(signature);
        }
        for glyph in run.glyphs() {
            let transform = props.transform * glyph.transform();
            if let Some((prev, width)) = self.previous {
                let next = prev.inverse() * (transform * Point::ZERO);
                // Hayro normalizes font outlines to 1,000 units per em.
                let (along, across) = match run.writing_mode() {
                    WritingMode::Horizontal => (next.x, next.y),
                    WritingMode::Vertical => (-next.y, next.x),
                };
                if across.abs() > 500. || along < -500. {
                    self.writer.push("\n")?;
                } else if along - width > 180. && !self.writer.last_space {
                    self.writer.push(" ")?;
                }
            }
            let advance = match &**glyph {
                Glyph::Outline(g) => g.advance_width(),
                Glyph::Type3(g) => g.advance_width(),
            };
            self.previous = Some((transform, f64::from(advance.unwrap_or(1000.))));
            match glyph.as_unicode() {
                Some(BfString::Char(c)) => self.writer.push(c.encode_utf8(&mut [0; 4]))?,
                Some(BfString::String(s)) => self.writer.push(&s)?,
                None => self.writer.push("\u{fffd}")?,
            }
        }
        Ok(())
    }
}

impl Device<'_> for Page<'_> {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'_>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'_>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, '_>, props: DrawProps<'_>, mode: &DrawMode) {
        if self.error.is_none() {
            self.error = self.run(run, props, mode).err();
        }
    }
    fn draw_image(&mut self, _: Image<'_, '_>, _: ImageDrawProps<'_>) {}
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

pub(super) fn extract(immutable: &File) -> Result<Text> {
    // This unlinked private snapshot has exactly one writer, which finished before mapping.
    let mapping = unsafe { memmap2::Mmap::map(immutable) }?;
    let pdf = Pdf::new(Arc::new(mapping)).map_err(|e| anyhow::anyhow!("read PDF: {e:?}"))?;
    anyhow::ensure!(!pdf.pages().is_empty(), "PDF has no readable pages");
    let temp = tempfile::tempfile()?;
    let mut writer = Writer {
        file: BufWriter::new(temp),
        hash: Sha256::new(),
        len: 0,
        has_text: false,
        last_space: false,
    };
    let mut pages = Vec::new();
    for page in pdf.pages().iter() {
        if !pages.is_empty() {
            writer.push("\u{000c}")?;
        }
        pages.push(writer.len);
        let cache = InterpreterCache::new();
        let (w, h) = page.render_dimensions();
        let mut ctx = Context::new(
            Affine::IDENTITY,
            Rect::new(0., 0., w.into(), h.into()),
            &cache,
            pdf.xref(),
            InterpreterSettings::default(),
        );
        let mut device = Page {
            writer: &mut writer,
            previous: None,
            fill: None,
            error: None,
        };
        interpret_page(page, &mut ctx, &mut device);
        if let Some(e) = device.error {
            return Err(e.into());
        }
    }
    let temp = writer.file.into_inner().map_err(|e| e.into_error())?;
    Ok(Text {
        length: writer.len,
        pages,
        spool: format!("{}.txt", crate::records::hex(&writer.hash.finalize())),
        staged: Some(temp),
        has_text: writer.has_text,
    })
}
