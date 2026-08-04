//! WebAssembly bindings for anydoc, for JS runtimes that can't load a native
//! addon (Cloudflare Workers, Deno Deploy, browsers). Node.js users should
//! prefer `@firecrawl/anydoc`, which is faster and has no `wasm32` overhead.
//!
//! Scope is intentionally the bytes-in/Markdown-out path only. The
//! `to_document` document model (with embedded assets) is not exposed here;
//! add it if a consumer needs it.

use wasm_bindgen::prelude::*;

/// Input format, named after the extension that identifies it. Container
/// variants that share a parser (`.docm`, `.xlsm`, `.ppsx`, ...) map onto
/// these.
#[wasm_bindgen]
#[derive(Clone, Copy)]
#[allow(non_camel_case_types)]
pub enum Format {
    doc,
    docx,
    odt,
    /// pdf-inspector emits Markdown directly; there is no document-model form.
    pdf,
    ppt,
    pptx,
    rtf,
    epub,
    xlsx,
    ods,
    odp,
    csv,
}

impl From<Format> for anydoc::Format {
    fn from(format: Format) -> Self {
        match format {
            Format::doc => anydoc::Format::Doc,
            Format::docx => anydoc::Format::Docx,
            Format::odt => anydoc::Format::Odt,
            Format::pdf => anydoc::Format::Pdf,
            Format::ppt => anydoc::Format::Ppt,
            Format::pptx => anydoc::Format::Pptx,
            Format::rtf => anydoc::Format::Rtf,
            Format::epub => anydoc::Format::Epub,
            Format::xlsx => anydoc::Format::Excel,
            Format::ods => anydoc::Format::Ods,
            Format::odp => anydoc::Format::Odp,
            Format::csv => anydoc::Format::Csv,
        }
    }
}

impl From<anydoc::Format> for Format {
    fn from(format: anydoc::Format) -> Self {
        match format {
            anydoc::Format::Doc => Format::doc,
            anydoc::Format::Docx => Format::docx,
            anydoc::Format::Odt => Format::odt,
            anydoc::Format::Pdf => Format::pdf,
            anydoc::Format::Ppt => Format::ppt,
            anydoc::Format::Pptx => Format::pptx,
            anydoc::Format::Rtf => Format::rtf,
            anydoc::Format::Epub => Format::epub,
            anydoc::Format::Excel => Format::xlsx,
            anydoc::Format::Ods => Format::ods,
            anydoc::Format::Odp => Format::odp,
            anydoc::Format::Csv => Format::csv,
        }
    }
}

/// Detect the format from the content itself: the signature and identity each
/// container specification designates (PDF header, RTF open group, OLE stream
/// names, ZIP package mimetype/content types). Plain-text formats (CSV) carry
/// no signature and return `undefined`; so does anything unrecognized.
#[wasm_bindgen(js_name = formatFromBytes)]
pub fn format_from_bytes(bytes: &[u8]) -> Option<Format> {
    anydoc::Format::from_bytes(bytes).map(Format::from)
}

/// The format an extension names, with or without a leading dot.
#[wasm_bindgen(js_name = formatFromExtension)]
pub fn format_from_extension(extension: &str) -> Option<Format> {
    anydoc::Format::from_extension(extension.trim_start_matches('.')).map(Format::from)
}

/// Convert an in-memory document to Markdown. Without a format, it is
/// detected from the content, which signature-less formats (CSV) have to name
/// explicitly.
#[wasm_bindgen(js_name = toMarkdownBytes)]
pub fn to_markdown_bytes(bytes: &[u8], format: Option<Format>) -> Result<String, JsError> {
    anydoc::to_markdown_bytes(bytes, format.map(Into::into)).map_err(|e| JsError::new(&e.to_string()))
}
