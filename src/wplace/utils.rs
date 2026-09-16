use std::io::Cursor;

use image::{DynamicImage, ImageReader, RgbaImage, imageops};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

pub(crate) type ImageCrop = (u32, u32, u32, u32);

fn image_error(action: &str, error: impl std::fmt::Display) -> PyErr {
    PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("Failed to {action} image: {error}"))
}

pub(crate) fn image_dimensions(bytes: &[u8]) -> PyResult<(u32, u32)> {
    ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| image_error("inspect", error))?
        .into_dimensions()
        .map_err(|error| image_error("inspect", error))
}

pub(crate) fn crop_rgba(image: RgbaImage, crop: Option<ImageCrop>) -> PyResult<RgbaImage> {
    let Some((x, y, width, height)) = crop else {
        return Ok(image);
    };

    let right = x.checked_add(width);
    let bottom = y.checked_add(height);
    if width == 0
        || height == 0
        || right.is_none_or(|right| right > image.width())
        || bottom.is_none_or(|bottom| bottom > image.height())
    {
        let msg = format!(
            "Crop ({x}, {y}, {width}, {height}) must fit within image dimensions {}x{}.",
            image.width(),
            image.height()
        );
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(msg));
    }

    Ok(imageops::crop_imm(&image, x, y, width, height).to_image())
}

pub(crate) trait LoadableImage {
    fn as_bytes(&self) -> &[u8];

    fn to_image(&self) -> PyResult<DynamicImage> {
        image::load_from_memory(self.as_bytes()).map_err(|error| image_error("load", error))
    }

    fn to_rgba_image(&self, crop: Option<ImageCrop>) -> PyResult<RgbaImage> {
        crop_rgba(self.to_image()?.into_rgba8(), crop)
    }
}

impl LoadableImage for [u8] {
    fn as_bytes(&self) -> &[u8] {
        self
    }
}

impl LoadableImage for Vec<u8> {
    fn as_bytes(&self) -> &[u8] {
        self
    }
}

impl LoadableImage for &Bound<'_, PyBytes> {
    fn as_bytes(&self) -> &[u8] {
        PyBytesMethods::as_bytes(*self)
    }
}

pub(crate) trait ImageBufferDump {
    fn to_py_png_bytes(&self) -> PyResult<Py<PyBytes>>;
}

impl ImageBufferDump for image::RgbaImage {
    fn to_py_png_bytes(&self) -> PyResult<Py<PyBytes>> {
        let mut buffer = Vec::new();
        self.write_to(&mut Cursor::new(&mut buffer), image::ImageFormat::Png)
            .map_err(|e| {
                let msg = format!("Failed to encode image: {}", e);
                PyErr::new::<pyo3::exceptions::PyValueError, _>(msg)
            })?;
        Python::attach(|py| Ok(PyBytes::new(py, &buffer).into()))
    }
}
