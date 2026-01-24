use swr_gpu::image::{Extent3D, Format, Type};

#[derive(Clone, Copy)]
pub struct ImageId(pub(crate) usize);

pub struct ImageCreateInfo {
    pub extent: Extent3D,
    pub format: Format,
    pub img_type: Type,
}
