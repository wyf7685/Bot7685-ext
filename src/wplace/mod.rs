mod color_distance;
mod color_map;
mod compare;
mod group;
mod image_compose;
mod overlay;
mod quantize;
mod template_image;
mod utils;

use pyo3::prelude::*;

#[pymodule(name = "wplace")]
pub mod py_wplace {
    use super::*;

    #[pymodule_export]
    use super::{
        compare::wplace_template_compare,
        group::wplace_group_adjacent,
        image_compose::wplace_compose_tiles,
        overlay::wplace_template_overlay,
        quantize::wplace_quantize_template,
        template_image::{wplace_template_dimensions, wplace_template_thumbnail_rgba},
    };

    #[pymodule_init]
    fn module_init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add(
            "COLORS_MAP",
            color_map::COLORS_MAP_VEC.clone().into_pyobject(m.py())?,
        )?;
        Ok(())
    }
}
