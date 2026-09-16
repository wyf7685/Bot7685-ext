use image::{GenericImageView, Pixel};
use pyo3::{prelude::*, types::PyBytes};

use crate::wplace::utils::*;

fn template_overlay(
    template_bytes: &[u8],
    actual_bytes: &[u8],
    overlay_alpha: u8,
) -> PyResult<Vec<u8>> {
    // 从字节流加载图像
    let template_img = template_bytes.to_image()?;
    let actual_img = actual_bytes.to_image()?;

    // 检查图像尺寸是否匹配
    let (width, height) = template_img.dimensions();
    if (width, height) != actual_img.dimensions() {
        let msg = "Template and actual images must have the same dimensions.";
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(msg));
    }

    let template_rgba = template_img.to_rgba8();
    let mut actual_rgba = actual_img.to_rgba8();

    for y in 0..height {
        for x in 0..width {
            let template_pixel = template_rgba.get_pixel(x, y);
            let actual_pixel = actual_rgba.get_pixel(x, y);
            if template_pixel[3] != 0
                && (actual_pixel[3] == 0 || template_pixel.to_rgb() != actual_pixel.to_rgb())
            {
                let new_pixel = image::Rgba([
                    template_pixel[0],
                    template_pixel[1],
                    template_pixel[2],
                    overlay_alpha,
                ]);
                actual_rgba.put_pixel(x, y, new_pixel);
            }
        }
    }

    actual_rgba.to_png_bytes()
}

#[pyfunction(name = "template_overlay")]
pub(crate) fn wplace_template_overlay(
    py: Python<'_>,
    template_bytes: Vec<u8>,
    actual_bytes: Vec<u8>,
    overlay_alpha: u8,
) -> PyResult<Py<PyBytes>> {
    let png = py.detach(move || template_overlay(&template_bytes, &actual_bytes, overlay_alpha))?;
    Ok(PyBytes::new(py, &png).unbind())
}
