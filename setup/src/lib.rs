//! The global setup.
//!
//! Define the world space here. See [`Space`] for more information. The engine
//! needs the following items, so keep their names:
//!
//! - [`WorldSpace`]
//! - [`BASE_VIEW_HEIGHT`]
//! - [`DEPTH_MARGIN`]
//!
//! Feel free to add anything else related to the setup, but do not depend on
//! the engine or the game. Games can access this crate as `isomancy::setup`.

#![warn(missing_docs)]

use bytemuck::{Pod, Zeroable};
use isomancy_math::{HexSpace3D, Matrix, Space};

/// The world space.
///
/// It forms the foundation of the world. By default, it has a hexagonal basis
/// with a perpendicular height axis.
///
/// Vectors can only be sent to the GPU if their space implements [`Pod`] and
/// [`Zeroable`]. Deriving `Pod` requires `#[repr(transparent)]` or `#[repr(C)]`.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Pod, Zeroable)]
pub struct WorldSpace;
impl Space<3> for WorldSpace {
    const BASIS: Matrix<3, 3> = HexSpace3D::BASIS;
}

/// Reference units spanned by the viewport's height at `zoom == 1.0`. Larger shows
/// more of the map; zoom scales it.
pub const BASE_VIEW_HEIGHT: f32 = 16.0;

/// Extra depth, in reference units, on both sides of the `look_at` point. It does
/// not shrink with the zoom, so tall geometry is not clipped when zoomed in.
/// Anything on screen up to `DEPTH_MARGIN / √3` above the `look_at` point fits.
pub const DEPTH_MARGIN: f32 = 16.0;
