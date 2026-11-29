use crate::{Hex, HexOrientation, OffsetHexMode, storage::HexStore};
use glam::{IVec2, UVec2};
#[cfg(feature = "rayon")]
use rayon::prelude::*;
use std::fmt::Debug;

/// [`Vec`] Based storage for rectangular maps.
///
/// > See [this article](https://www.redblobgames.com/grids/hexagons/#map-storage)
///
/// [`RectMap`] is made for _rectangular_ large _dense_ maps, utilizing some
/// tricks to map [`Hex`] coordinate to a positive 1D array.
///
/// It can be used only if:
/// - The map is a rectanglar shape
/// - The map is _dense_
/// - No coordinate will be added or removed from the map
///
/// If your use case doesn't match all of the above, use a
/// [`std::collections::HashMap`] instead
///
/// # Example
/// ```rust
/// use hexx::{
///     storage::{HexStore, RectMap, RectMetadata, WrapStrategy},
///     *,
/// };
///
/// let rect_map = RectMetadata::from_half_size(UVec2 { x: 8, y: 4 })
///     .with_orientation(HexOrientation::Pointy)
///     .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp])
///     .build_default::<i32>();
///
/// assert_eq!(rect_map.get(Hex::new(0, 0)), Some(&0));
/// ```
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "bevy_reflect", derive(bevy_reflect::Reflect))]
#[derive(Clone)]
pub struct RectMap<T> {
    inner: Vec<T>,
    meta: RectMetadata,
}

/// Metadata struct for [`RectMap`]
///
/// # Example
/// ```rust
/// # use hexx::{
/// #    storage::{HexStore, RectMap, RectMetadata, WrapStrategy},
/// #    *,
/// # };
/// let rect_hex_map = RectMetadata::from_half_size(UVec2::new(8, 12))
///     .with_orientation(HexOrientation::Pointy)
///     .with_offset_mode(OffsetHexMode::Odd)
///     .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp])
///     .build_default::<i32>();
/// let hex = Hex::new(0, 0);
///
/// assert_eq!(rect_hex_map.get(hex), Some(&0_i32));
/// assert_eq!(rect_hex_map.wrapped_get(hex), &0_i32);
/// ```
#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "bevy_reflect", derive(bevy_reflect::Reflect))]
pub struct RectMetadata {
    /// the hex layout of the map
    orientation: HexOrientation,
    /// the offset mode of the map
    offset_mode: OffsetHexMode,
    /// the offset coordinate for the start element of the flat vec
    ///
    /// it represent the minimum offset coordinate element-wise among whole map
    start: IVec2,
    /// dimension of the map
    dim: UVec2,
    /// the wrapping strategy for indexing
    ///
    /// this only affect result of [`RectMap::wrapped_get`] and
    /// [`RectMap::wrapped_get_mut`]
    wrap_strategies: [WrapStrategy; 2],
}

/// Wrapping Strategy for when try to [`RectMap::wrapped_get`] and
/// [`RectMap::wrapped_get_mut`]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "facet", derive(facet::Facet))]
#[cfg_attr(feature = "bevy_reflect", derive(bevy_reflect::Reflect))]
#[repr(u8)]
pub enum WrapStrategy {
    /// Clamp (offset) coordinate to `min` and `max - 1`
    ///
    /// useful for latitude/vertical coordinate
    Clamp,
    /// Cycle (offset) coordinate to range of`min` and `max - 1`
    ///
    /// useful for longitude/horizontal coordinate
    Cycle,
}

impl RectMetadata {
    /// Create a new [`RectMetadata`] with half size
    ///
    /// # Arguments
    /// * `half_size` - the half span of the map
    ///
    /// the resulting map will have:
    /// - columns: `-half_size[0]..(half_size[0] - 1)`, and
    /// - rows: `-half_size[1]..(half_size[1] - 1)`, and
    #[must_use]
    pub fn from_half_size(half_size: impl Into<UVec2>) -> Self {
        let half_size = half_size.into();
        Self {
            start: -half_size.as_ivec2(),
            dim: 2 * half_size,
            orientation: HexOrientation::Pointy,
            offset_mode: OffsetHexMode::Odd,
            wrap_strategies: [WrapStrategy::Cycle, WrapStrategy::Clamp],
        }
    }
    /// Create a new [`RectMetadata`] with start and end
    ///
    /// # Arguments
    /// * `start` - the element wise minimum offset coordinate in the map
    /// * `end` - the element wise maximum offset coordinate in the map
    ///
    /// the resulting map will have:
    /// - columns: `start[0]..max(start[0], end[0])`
    /// - rows: `start[1]..max(start[1], end[1])`
    #[must_use]
    pub fn from_start_end(start: IVec2, end: IVec2) -> Self {
        Self {
            start,
            dim: (end.max(start) - start).as_uvec2(),
            orientation: HexOrientation::Pointy,
            offset_mode: OffsetHexMode::Odd,
            wrap_strategies: [WrapStrategy::Cycle, WrapStrategy::Clamp],
        }
    }
    /// create a new [`RectMetadata`] with start and dimension
    ///
    /// # Arguments
    /// * `start` - the element wise minimum offset coordinate in the map
    /// * `dim` - the dimension of the map
    ///
    /// the resulting map will have:
    /// - columns: `start[0]..(start[0] + dim[0])`
    /// - rows: `start[1]..(start[1] + dim[1])`
    #[must_use]
    pub const fn from_start_dim(start: IVec2, dim: UVec2) -> Self {
        Self {
            start,
            dim,
            orientation: HexOrientation::Pointy,
            offset_mode: OffsetHexMode::Odd,
            wrap_strategies: [WrapStrategy::Cycle, WrapStrategy::Clamp],
        }
    }
    /// Sets map half size
    ///
    /// # Arguments
    /// * `half_size` - the half span of the map
    ///
    /// the resulting map will have:
    /// - columns: `-half_size[0]..(half_size[0] - 1)`, and
    /// - rows: `-half_size[1]..(half_size[1] - 1)`, and
    #[must_use]
    pub fn with_half_size(mut self, half_size: IVec2) -> Self {
        self.start = -half_size.abs();
        self.dim = (2 * half_size.abs()).as_uvec2();
        self
    }
    /// Sets start and end coordinates
    ///
    /// # Arguments
    /// * `start` - the element wise minimum offset coordinate in the map
    /// * `end` - the element wise maximum offset coordinate in the map
    ///
    /// the resulting map will have:
    /// - columns: `start[0]..max(start[0], end[0])`
    /// - rows: `start[1]..max(start[1], end[1])`
    #[must_use]
    pub fn with_start_end(mut self, start: IVec2, end: IVec2) -> Self {
        self.start = start;
        self.dim = (end.max(start) - start).as_uvec2();
        self
    }
    /// Sets the start coordinate and map dimension
    ///
    /// # Arguments
    /// * `start` - the element wise minimum offset coordinate in the map
    /// * `dim` - the dimension of the map
    ///
    /// the resulting map will have:
    /// - columns: `start[0]..(start[0] + dim[0])`
    /// - rows: `start[1]..(start[1] + dim[1])`
    #[must_use]
    pub const fn with_start_dim(mut self, start: IVec2, dim: UVec2) -> Self {
        self.start = start;
        self.dim = dim;
        self
    }
    /// Sets Hexagonal orientation
    #[must_use]
    pub const fn with_orientation(mut self, orientation: HexOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    /// Setes coordinate offset mode
    #[must_use]
    pub const fn with_offset_mode(mut self, offset_mode: OffsetHexMode) -> Self {
        self.offset_mode = offset_mode;
        self
    }
    /// Sets the wrapping strategy
    ///
    /// this only affect result of [`RectMap::wrapped_get`] and
    /// [`RectMap::wrapped_get_mut`]
    #[must_use]
    pub const fn with_wrap_strategies(mut self, wrap_strategies: [WrapStrategy; 2]) -> Self {
        self.wrap_strategies = wrap_strategies;
        self
    }

    /// Build the map with function to eval value
    /// # Example
    /// ```rust
    /// # use hexx::{
    /// #    storage::{HexStore, RectMap, RectMetadata, WrapStrategy},
    /// #    *,
    /// # };
    /// let rect_map = RectMetadata::from_half_size(UVec2 { x: 8, y: 4 })
    ///     .with_orientation(HexOrientation::Pointy)
    ///     .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp])
    ///     .build(|hex| hex.x + hex.y);
    ///
    /// assert_eq!(rect_map.get(Hex::new(0, 0)), Some(&0));
    /// ```
    #[inline]
    pub fn build<T>(self, values: impl FnMut(Hex) -> T) -> RectMap<T> {
        RectMap::new(self, values)
    }

    /// Build the map with function to eval value using parallel processing with
    /// `rayon`
    #[inline]
    #[cfg(feature = "rayon")]
    pub fn build_parallel<T, F>(self, values: F) -> RectMap<T>
    where
        F: Fn(Hex) -> T + Send + Sync,
        T: Send,
    {
        RectMap::new_parallel(self, values)
    }

    /// Builds map with default values
    /// # Example
    /// ```rust
    /// # use hexx::{
    /// #    storage::{HexStore, RectMap, RectMetadata, WrapStrategy},
    /// #    *,
    /// # };
    /// let rect_map = RectMetadata::from_half_size(UVec2 { x: 8, y: 4 })
    ///     .with_orientation(HexOrientation::Pointy)
    ///     .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp])
    ///     .build_default::<i32>();
    ///
    /// assert_eq!(rect_map.get(Hex::new(0, 0)), Some(&0));
    /// ```
    #[must_use]
    pub fn build_default<T: Default>(self) -> RectMap<T> {
        RectMap::default_values(self)
    }

    /// Builds a [`RectMap`] filled with default values, in parallel
    #[cfg(feature = "rayon")]
    #[must_use]
    pub fn build_default_parallel<T: Default + Send>(self) -> RectMap<T> {
        RectMap::default_values_parallel(self)
    }

    /// get the hex orientation of the map
    #[must_use]
    #[inline]
    pub const fn orientation(&self) -> HexOrientation {
        self.orientation
    }
    /// get the offset mode of the map
    #[must_use]
    #[inline]
    pub const fn offset_mode(&self) -> OffsetHexMode {
        self.offset_mode
    }
    /// get the dimension of the map
    #[must_use]
    #[inline]
    pub const fn dim(&self) -> UVec2 {
        self.dim
    }
    /// get the wrap strategies of the map
    #[must_use]
    #[inline]
    pub const fn wrap_strategies(&self) -> [WrapStrategy; 2] {
        self.wrap_strategies
    }

    // ================================
    // Forward Coordinate Conversion
    // ================================
    /// calculate hex coordinate from index
    ///
    /// infallible
    ///
    /// - `idx` `Vec` index
    /// - => `rc` 2D view of `Vec`
    /// - => `ij` offset coordinate
    /// - => `hex`
    fn idx_to_hex(&self, idx: usize) -> Hex {
        let ij = self.idx_to_ij(idx);
        self.ij_to_hex(ij)
    }

    #[expect(clippy::cast_possible_truncation)]
    fn idx_to_ij(&self, idx: usize) -> IVec2 {
        let idx = idx as u32;
        let rc = UVec2::new(idx % self.dim.x, idx / self.dim.x);
        rc.as_ivec2() + self.start
    }

    const fn ij_to_hex(&self, ij: IVec2) -> Hex {
        Hex::from_offset_coordinates(ij.to_array(), self.offset_mode, self.orientation)
    }

    // ================================
    // Backward Coordinate Conversion
    // ================================
    /// `None` if outside map
    fn hex_to_idx(&self, hex: Hex) -> Option<usize> {
        let ij = self.hex_to_offset(hex);
        self.contains_offset(ij).then(|| self.ij_to_idx(ij))
    }

    /// fallable input, internal
    ///
    /// - `ij` offset coordinate
    /// - => `rc` 2D view of `Vec`
    /// - => `idx` `Vec` index
    fn ij_to_idx(&self, ij: IVec2) -> usize {
        let rc = (ij - self.start).as_uvec2();
        (rc.x + rc.y * self.dim.x) as usize
    }

    /// Calculate offset coordinate from hex for map's orientation and offset
    /// mode
    #[must_use]
    pub fn hex_to_offset(&self, hex: Hex) -> IVec2 {
        hex.to_offset_coordinates(self.offset_mode, self.orientation)
            .into()
    }

    /// Wrap if `hex` lie outside of layout
    fn wrapped_hex_to_idx(&self, hex: Hex) -> usize {
        let ij = self.hex_to_offset(hex);
        let ij = self.wrap_offset(ij);
        self.ij_to_idx(ij)
    }

    /// Wrap a offset coordinate to ensure it fall inside the map
    #[must_use]
    pub fn wrap_offset(&self, offset: impl Into<IVec2>) -> IVec2 {
        let dim = self.dim.as_ivec2();
        let end = self.start + dim;
        let mut offset = offset.into();

        if self.wrap_strategies[0] == WrapStrategy::Cycle {
            while offset.x < self.start.x {
                offset.x += dim.x;
            }
            while offset.x >= end.x {
                offset.x -= dim.x;
            }
        } else {
            offset.x = offset.x.clamp(self.start.x, end.x - 1);
        }

        if self.wrap_strategies[1] == WrapStrategy::Cycle {
            while offset.y < self.start.y {
                offset.y += dim.y;
            }
            while offset.y >= end.y {
                offset.y -= dim.y;
            }
        } else {
            offset.y = offset.y.clamp(self.start.y, end.y - 1);
        }

        offset
    }

    /// Wrap a Hex to ensure it fall inside the map
    #[must_use]
    pub fn wrap_hex(&self, hex: Hex) -> Hex {
        let ij = self.hex_to_offset(hex);
        let ij = self.wrap_offset(ij);
        self.ij_to_hex(ij)
    }

    // ================================
    // Contains
    // ================================
    /// whether the map contains certain `Hex`
    #[must_use]
    pub fn contains_hex(&self, hex: Hex) -> bool {
        self.contains_offset(self.hex_to_offset(hex))
    }
    /// whether the map contains certain offset coordinate
    #[must_use]
    pub fn contains_offset(&self, offset_coord: impl Into<IVec2>) -> bool {
        let offset_coord = offset_coord.into();
        offset_coord
            == offset_coord.clamp(self.start, self.start + self.dim.as_ivec2() - IVec2::ONE)
            && !self.is_empty()
    }

    // ================================
    // Iteration
    // ================================
    /// total size of the map
    ///
    /// # Panics
    ///
    /// Panics if `dim.x * dim.y` overflows `u32`
    #[must_use]
    #[inline]
    pub const fn len(&self) -> usize {
        self.dim
            .x
            .checked_mul(self.dim.y)
            .expect("`dim.x * dim.y` overflows `u32`") as usize
    }

    /// whether of not the map layout is empty
    #[must_use]
    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// iterator over the hexagonal coordinates in the map.
    pub fn iter_hex(&self) -> impl ExactSizeIterator<Item = Hex> {
        (0..self.len()).map(|idx| self.idx_to_hex(idx))
    }
    /// Parallel iterator over the hexagonal coordinates in the map.
    #[cfg(feature = "rayon")]
    #[must_use]
    pub fn iter_par_hex(&self) -> impl IndexedParallelIterator<Item = Hex> {
        (0..self.len())
            .into_par_iter()
            .map(|idx| self.idx_to_hex(idx))
    }
    /// iterator over the offset coordinates in the map.
    pub fn iter_offset(&self) -> impl ExactSizeIterator<Item = IVec2> {
        (0..self.len()).map(|idx| self.idx_to_ij(idx))
    }
    /// Parallel iterator over the offset coordinates in the map.
    #[cfg(feature = "rayon")]
    #[must_use]
    pub fn iter_par_offset(&self) -> impl IndexedParallelIterator<Item = IVec2> {
        (0..self.len())
            .into_par_iter()
            .map(|idx| self.idx_to_ij(idx))
    }
}

impl<T> RectMap<T> {
    /// Creates and fills a rectangular shaped map
    ///
    /// # Arguments
    /// * `meta` - The meta data for the map to create.
    /// * `values` - Function called for each coordinate to fill the map
    ///
    /// # Example
    /// ```
    /// # use hexx::{
    /// #     storage::{HexStore, RectMap, RectMetadata, WrapStrategy},
    /// #     *,
    /// # };
    ///
    /// let meta = RectMetadata::from_half_size(UVec2 { x: 8, y: 4 })
    ///     .with_orientation(HexOrientation::Pointy)
    ///     .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp]);
    /// let rect_map = RectMap::new(meta, |hex| hex.x + hex.y);
    ///
    /// assert_eq!(rect_map.get(Hex::new(0, 0)), Some(&0));
    /// ```
    #[must_use]
    pub fn new(meta: RectMetadata, values: impl FnMut(Hex) -> T) -> Self {
        let inner = meta.iter_hex().map(values).collect();
        Self { inner, meta }
    }

    /// Creates and fills a rectangular shaped map using parallel processing
    /// with `rayon`
    ///
    /// # Arguments
    /// * `meta` - The meta data for the map to create.
    /// * `values` - Function called for each coordinate to fill the map
    #[cfg(feature = "rayon")]
    pub fn new_parallel<F>(meta: RectMetadata, values: F) -> Self
    where
        F: Fn(Hex) -> T + Send + Sync,
        T: Send,
    {
        let mut inner = Vec::with_capacity(meta.len());
        meta.iter_par_hex().map(values).collect_into_vec(&mut inner);
        Self { inner, meta }
    }

    /// get the [`RectMetadata`] of the map.
    #[must_use]
    #[inline]
    pub const fn meta(&self) -> &RectMetadata {
        &self.meta
    }

    /// Creates and fills a rectangular shaped map using default values
    ///
    /// # Arguments
    /// * `meta` - The meta data for the map to create.
    ///
    /// # Example
    /// ```
    /// # use hexx::{
    /// #    storage::{HexStore, RectMap, RectMetadata, WrapStrategy},
    /// #    *,
    /// # };
    ///
    /// let meta = RectMetadata::from_half_size(UVec2 { x: 8, y: 4 })
    ///     .with_orientation(HexOrientation::Pointy)
    ///     .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp]);
    /// let rect_map = RectMap::default_values(meta);
    ///
    /// assert_eq!(rect_map.get(Hex::new(0, 0)), Some(&0));
    /// ```
    #[must_use]
    #[inline]
    pub fn default_values(meta: RectMetadata) -> Self
    where
        T: Default,
    {
        Self::new(meta, |_| Default::default())
    }

    /// Creates and fills a rectangular shaped map using default values and
    /// parallel processing with `rayon`
    ///
    /// # Arguments
    /// * `meta` - The meta data for the map to create.
    #[cfg(feature = "rayon")]
    #[must_use]
    #[inline]
    pub fn default_values_parallel(meta: RectMetadata) -> Self
    where
        T: Default + Send,
    {
        Self::new_parallel(meta, |_| Default::default())
    }

    /// Returns a reference the stored value associated with offset coordinate.
    /// Returns `None` if `offset_coord` is out of bounds
    #[must_use]
    pub fn get_by_offset(&self, offset_coord: impl Into<IVec2>) -> Option<&T> {
        let offset_coord = offset_coord.into();
        if self.contains_offset(offset_coord) {
            let idx = self.ij_to_idx(offset_coord);
            Some(&self.inner[idx])
        } else {
            None
        }
    }
    /// Returns a mutable reference the stored value associated with offset
    /// coordinate. Returns `None` if `offset_coord` is out of bounds
    #[must_use]
    pub fn get_mut_by_offset(&mut self, offset_coord: impl Into<IVec2>) -> Option<&mut T> {
        let offset_coord = offset_coord.into();
        if self.contains_offset(offset_coord) {
            let idx = self.ij_to_idx(offset_coord);
            Some(&mut self.inner[idx])
        } else {
            None
        }
    }

    // ================================
    // Wrapped Index
    // ================================
    /// Returns a reference the stored value associated with hexagonal
    /// coordinate Wrap if `hex` lie outside of layout
    #[must_use]
    pub fn wrapped_get(&self, hex: Hex) -> &T {
        let idx = self.wrapped_hex_to_idx(hex);
        &self.inner[idx]
    }

    /// Returns a mutable reference the stored value associated with hexagonal
    /// coordinate Wrap if `hex` lie outside of layout
    #[must_use]
    pub fn wrapped_get_mut(&mut self, hex: Hex) -> &mut T {
        let idx = self.wrapped_hex_to_idx(hex);
        &mut self.inner[idx]
    }

    /// Returns a reference the stored value associated with offset coordinate
    /// Wrap if `hex` lie outside of layout
    #[must_use]
    pub fn wrapped_get_by_offset(&self, offset_coord: impl Into<IVec2>) -> &T {
        let wrapped = self.wrap_offset(offset_coord);
        let idx = self.ij_to_idx(wrapped);
        &self.inner[idx]
    }
    /// Returns a mutable reference the stored value associated with offset
    /// coordinate Wrap if `hex` lie outside of layout
    #[must_use]
    pub fn wrapped_get_mut_by_offset(&mut self, offset_coord: impl Into<IVec2>) -> &mut T {
        let wrapped = self.wrap_offset(offset_coord);
        let idx = self.ij_to_idx(wrapped);
        &mut self.inner[idx]
    }
}

impl<T> std::ops::Deref for RectMap<T> {
    type Target = RectMetadata;
    #[inline]
    fn deref(&self) -> &Self::Target {
        self.meta()
    }
}

impl<T> HexStore<T> for RectMap<T> {
    fn get(&self, hex: crate::Hex) -> Option<&T> {
        let idx = self.meta.hex_to_idx(hex)?;
        self.inner.get(idx)
    }
    fn get_mut(&mut self, hex: crate::Hex) -> Option<&mut T> {
        let idx = self.meta.hex_to_idx(hex)?;
        self.inner.get_mut(idx)
    }
    #[inline]
    fn values<'s>(&'s self) -> impl ExactSizeIterator<Item = &'s T>
    where
        T: 's,
    {
        self.inner.iter()
    }
    #[inline]
    fn values_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = &'s mut T>
    where
        T: 's,
    {
        self.inner.iter_mut()
    }
    #[inline]
    fn iter<'s>(&'s self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s T)>
    where
        T: 's,
    {
        self.values().enumerate().map(|(i, value)| {
            let hex = self.meta.idx_to_hex(i);
            (hex, value)
        })
    }
    #[inline]
    fn iter_mut<'s>(&'s mut self) -> impl ExactSizeIterator<Item = (crate::Hex, &'s mut T)>
    where
        T: 's,
    {
        let meta = self.meta; // `RectMetadata` is `Copy`
        self.values_mut().enumerate().map(move |(i, value)| {
            let hex = meta.idx_to_hex(i);
            (hex, value)
        })
    }
}

impl<T: Debug> Debug for RectMap<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RectMap")
            .field("inner", &self.inner)
            .field("meta", &self.meta)
            .finish()
    }
}

#[cfg(test)]
mod half_size_test {
    use super::*;

    // Test dimensions for creating RectHexMap instances.
    const HALF_SIZES: &[[u32; 2]] = &[
        [0, 0],
        [0, 1],
        [1, 1],
        [2, 2],
        [8, 4],
        [16, 8],
        [28, 8],
        [64, 128],
        [127, 201],
        [256, 512],
    ];

    const WRAP_STRATEGIES: &[[WrapStrategy; 2]] = &[
        [WrapStrategy::Clamp, WrapStrategy::Clamp],
        [WrapStrategy::Clamp, WrapStrategy::Cycle],
        [WrapStrategy::Cycle, WrapStrategy::Clamp],
        [WrapStrategy::Cycle, WrapStrategy::Cycle],
    ];

    /// Tests the conversion between index and hexagonal coordinates.
    #[test]
    fn idx_hex_test() {
        for dim in HALF_SIZES {
            let rect_map = RectMetadata::from_half_size(UVec2::from_array(*dim))
                .with_orientation(HexOrientation::Pointy)
                .with_offset_mode(OffsetHexMode::Odd)
                .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp])
                .build_default::<i32>();

            for idx in 0..rect_map.len() {
                let hex = rect_map.idx_to_hex(idx);
                assert!(rect_map.contains_hex(hex));
                let _idx = rect_map.hex_to_idx(hex);
                assert_eq!(Some(idx), _idx);
            }
            assert_eq!(rect_map.iter().count(), rect_map.len());
        }
    }

    /// Tests the containment of ij coordinates within the map.
    #[test]
    fn contains_test() {
        for dim in HALF_SIZES {
            let rect_map = RectMetadata::from_half_size(UVec2::from_array(*dim))
                .with_orientation(HexOrientation::Pointy)
                .with_offset_mode(OffsetHexMode::Odd)
                .with_wrap_strategies([WrapStrategy::Cycle, WrapStrategy::Clamp])
                .build_default::<i32>();

            let dim = [dim[0] as i32, dim[1] as i32];

            for a in -2..2 {
                for b in -2..2 {
                    for i in (2 * a * dim[0])..((2 * a + 1) * dim[0]) {
                        for j in (2 * b * dim[1])..((2 * b + 1) * dim[1]) {
                            assert_eq!(
                                a == 0 && b == 0,
                                rect_map.contains_offset(IVec2::new(i, j))
                            );
                            assert_eq!(
                                a == 0 && b == 0,
                                rect_map.get_by_offset(IVec2::new(i, j)).is_some()
                            );
                        }
                    }
                }
            }
        }
    }

    /// Tests the wrapping functionality of ij coordinates.
    #[test]
    fn wrap_test() {
        for dim in HALF_SIZES {
            for wrap_strategies in WRAP_STRATEGIES {
                let rect_map = RectMetadata::from_half_size(UVec2::from_array(*dim))
                    .with_orientation(HexOrientation::Pointy)
                    .with_offset_mode(OffsetHexMode::Odd)
                    .with_wrap_strategies(*wrap_strategies)
                    .build_default::<i32>();

                let dim = [dim[0] as i32, dim[1] as i32];

                for a in -2..2 {
                    for b in -2..2 {
                        let i_iter_a = (2 * a * dim[0] - dim[0])..((2 * a) * dim[0] + dim[0]);
                        let i_iter_b: Box<dyn Iterator<Item = i32>> =
                            if wrap_strategies[0] == WrapStrategy::Cycle {
                                Box::new(-dim[0]..dim[0])
                            } else {
                                Box::new(i_iter_a.clone().map(|i| i.clamp(-dim[0], dim[0] - 1)))
                            };

                        for (ia, ib) in i_iter_a.zip(i_iter_b) {
                            let j_iter_a = (2 * b * dim[1] - dim[1])..((2 * b) * dim[1] + dim[1]);
                            let j_iter_b: Box<dyn Iterator<Item = i32>> =
                                if wrap_strategies[1] == WrapStrategy::Cycle {
                                    Box::new(-dim[1]..dim[1])
                                } else {
                                    Box::new(j_iter_a.clone().map(|j| j.clamp(-dim[1], dim[1] - 1)))
                                };

                            for (ja, jb) in j_iter_a.zip(j_iter_b) {
                                let ij_a = IVec2::new(ia, ja);
                                let ij_b = IVec2::new(ib, jb);

                                let wij_a = rect_map.wrap_offset(ij_a);
                                let wij_b = rect_map.wrap_offset(ij_b);

                                assert_eq!(wij_a, wij_b);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Tests value construction
    #[test]
    fn construction_test() {
        for dim in HALF_SIZES {
            let rect_map =
                RectMetadata::from_half_size(UVec2::from_array(*dim)).build(|h| h.x * 1000 + h.y);

            for (h, v) in rect_map.iter() {
                assert_eq!(h.x * 1000 + h.y, *v);
            }
        }
    }
}

#[cfg(test)]
mod size_test {
    use super::*;

    #[test]
    #[should_panic(expected = "overflows")]
    fn len_overflow_panics() {
        let meta = RectMetadata::from_start_dim(IVec2::ZERO, UVec2::new(u32::MAX, 2));
        let _ = meta.len();
    }

    #[test]
    fn max_u32_len_is_accepted() {
        let meta = RectMetadata::from_start_dim(IVec2::ZERO, UVec2::new(u32::MAX, 1));
        assert_eq!(meta.len(), u32::MAX as usize);
    }
}

#[cfg(test)]
mod start_end_test {
    // ================================
    // Start End Test
    // ================================
    use super::*;

    const START_END: &[([i32; 2], [i32; 2])] = &[
        ([0, 0], [0, 0]),
        ([0, 0], [1, 1]),
        ([-1, -1], [1, 1]),
        ([-10, -10], [10, 10]),
        ([-10, -10], [15, 15]),
        ([0, 0], [15, 15]),
        ([0, 0], [-30, -30]),
        ([-17, -13], [31, 41]),
        ([-64, -64], [64, 64]),
    ];

    const WRAP_STRATEGIES: &[[WrapStrategy; 2]] = &[
        [WrapStrategy::Clamp, WrapStrategy::Clamp],
        [WrapStrategy::Clamp, WrapStrategy::Cycle],
        [WrapStrategy::Cycle, WrapStrategy::Clamp],
        [WrapStrategy::Cycle, WrapStrategy::Cycle],
    ];

    /// Tests the conversion between index and hexagonal coordinates.
    #[test]
    fn idx_hex_test() {
        for (start, end) in START_END {
            let rect_map =
                RectMetadata::from_start_end((*start).into(), (*end).into()).build_default::<i32>();

            for idx in 0..rect_map.len() {
                let hex = rect_map.idx_to_hex(idx);
                assert!(rect_map.contains_hex(hex));
                let ij = rect_map.hex_to_offset(hex);
                assert!(rect_map.contains_offset(ij));
                assert_eq!(Some(idx), rect_map.hex_to_idx(hex));
            }
            assert_eq!(rect_map.iter().count(), rect_map.len());
        }
    }

    /// Tests the containment of ij coordinates within the map.
    #[test]
    fn contains_test() {
        for (start, end) in START_END {
            let rect_map =
                RectMetadata::from_start_end((*start).into(), (*end).into()).build_default::<i32>();

            for i in (start[0] - 10)..(end[0] + 10) {
                for j in (start[1] - 10)..(end[1] + 10) {
                    let contain = (i >= start[0] && i < end[0]) && (j >= start[1] && j < end[1]);

                    println!(
                        "{:?} || {:?} - {:?} | {}, {} | {}",
                        rect_map.dim, start, end, i, j, contain
                    );

                    assert_eq!(rect_map.contains_offset([i, j]), contain);
                    assert_eq!(rect_map.get_by_offset([i, j]).is_some(), contain);
                }
            }
        }
    }

    /// Tests the wrapping functionality of ij coordinates.
    #[test]
    fn wrap_test() {
        for (start, end) in START_END {
            for wrap_strategies in WRAP_STRATEGIES {
                let rect_map = RectMetadata::from_start_end((*start).into(), (*end).into())
                    .with_wrap_strategies(*wrap_strategies)
                    .build_default::<i32>();

                let dim = [(end[0] - start[0]).max(0), (end[1] - start[1]).max(0)];

                for a in -2..2 {
                    for b in -2..2 {
                        let i_iter_a = (2 * a * dim[0] - dim[0])..((2 * a) * dim[0] + dim[0]);
                        let i_iter_b: Box<dyn Iterator<Item = i32>> =
                            if wrap_strategies[0] == WrapStrategy::Cycle {
                                Box::new(-dim[0]..dim[0])
                            } else {
                                Box::new(i_iter_a.clone().map(|i| i.clamp(-dim[0], dim[0] - 1)))
                            };

                        for (ia, ib) in i_iter_a.zip(i_iter_b) {
                            let j_iter_a = (2 * b * dim[1] - dim[1])..((2 * b) * dim[1] + dim[1]);
                            let j_iter_b: Box<dyn Iterator<Item = i32>> =
                                if wrap_strategies[1] == WrapStrategy::Cycle {
                                    Box::new(-dim[1]..dim[1])
                                } else {
                                    Box::new(j_iter_a.clone().map(|j| j.clamp(-dim[1], dim[1] - 1)))
                                };

                            for (ja, jb) in j_iter_a.zip(j_iter_b) {
                                let ij_a = IVec2::new(ia, ja);
                                let ij_b = IVec2::new(ib, jb);

                                let wij_a = rect_map.wrap_offset(ij_a);
                                let wij_b = rect_map.wrap_offset(ij_b);

                                assert_eq!(wij_a, wij_b);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Tests value construction
    #[test]
    fn construction_test() {
        for (start, end) in START_END {
            let rect_map = RectMetadata::from_start_end((*start).into(), (*end).into())
                .build(|h| h.x * 1000 + h.y);

            for (h, v) in rect_map.iter() {
                assert_eq!(h.x * 1000 + h.y, *v);
            }
        }
    }
}

#[cfg(test)]
mod start_dim_test {
    // ================================
    // Start End Test
    // ================================
    use super::*;

    const START_END: &[([i32; 2], [u32; 2])] = &[
        ([0, 0], [0, 0]),
        ([0, 0], [1, 1]),
        ([-1, -1], [1, 1]),
        ([-10, -10], [10, 10]),
        ([-10, -10], [15, 15]),
        ([0, 0], [15, 15]),
        ([0, 0], [30, 30]),
        ([-17, -13], [31, 41]),
        ([-64, -64], [64, 64]),
    ];

    const WRAP_STRATEGIES: &[[WrapStrategy; 2]] = &[
        [WrapStrategy::Clamp, WrapStrategy::Clamp],
        [WrapStrategy::Clamp, WrapStrategy::Cycle],
        [WrapStrategy::Cycle, WrapStrategy::Clamp],
        [WrapStrategy::Cycle, WrapStrategy::Cycle],
    ];

    /// Tests the conversion between index and hexagonal coordinates.
    #[test]
    fn idx_hex_test() {
        for (start, dim) in START_END {
            let rect_map =
                RectMetadata::from_start_dim((*start).into(), (*dim).into()).build_default::<i32>();

            for idx in 0..rect_map.len() {
                let hex = rect_map.idx_to_hex(idx);
                assert!(rect_map.contains_hex(hex));
                let ij = rect_map.hex_to_offset(hex);
                assert!(rect_map.contains_offset(ij));
                assert_eq!(Some(idx), rect_map.hex_to_idx(hex));
            }
            assert_eq!(rect_map.iter().count(), rect_map.len());
        }
    }

    /// Tests the containment of ij coordinates within the map.
    #[test]
    fn contains_test() {
        for (start, dim) in START_END {
            let rect_map =
                RectMetadata::from_start_dim((*start).into(), (*dim).into()).build_default::<i32>();

            for i in (start[0] - 10)..(start[0] + dim[0] as i32 + 10) {
                for j in (start[1] - 10)..(start[1] + dim[1] as i32 + 10) {
                    let contain = (i >= start[0] && i < start[0] + dim[0] as i32)
                        && (j >= start[1] && j < start[1] + dim[1] as i32);
                    assert_eq!(rect_map.contains_offset([i, j]), contain);
                    assert_eq!(rect_map.get_by_offset([i, j]).is_some(), contain);
                }
            }
        }
    }

    /// Tests the wrapping functionality of ij coordinates.
    #[test]
    fn wrap_test() {
        for (start, dim) in START_END {
            for wrap_strategies in WRAP_STRATEGIES {
                let rect_map = RectMetadata::from_start_dim((*start).into(), (*dim).into())
                    .with_wrap_strategies(*wrap_strategies)
                    .build_default::<i32>();

                let dim = [dim[0] as i32, dim[1] as i32];

                for a in -2..2 {
                    for b in -2..2 {
                        let i_iter_a = (2 * a * dim[0] - dim[0])..((2 * a) * dim[0] + dim[0]);
                        let i_iter_b: Box<dyn Iterator<Item = i32>> =
                            if wrap_strategies[0] == WrapStrategy::Cycle {
                                Box::new(-dim[0]..dim[0])
                            } else {
                                Box::new(i_iter_a.clone().map(|i| i.clamp(-dim[0], dim[0] - 1)))
                            };

                        for (ia, ib) in i_iter_a.zip(i_iter_b) {
                            let j_iter_a = (2 * b * dim[1] - dim[1])..((2 * b) * dim[1] + dim[1]);
                            let j_iter_b: Box<dyn Iterator<Item = i32>> =
                                if wrap_strategies[1] == WrapStrategy::Cycle {
                                    Box::new(-dim[1]..dim[1])
                                } else {
                                    Box::new(j_iter_a.clone().map(|j| j.clamp(-dim[1], dim[1] - 1)))
                                };

                            for (ja, jb) in j_iter_a.zip(j_iter_b) {
                                let ij_a = IVec2::new(ia, ja);
                                let ij_b = IVec2::new(ib, jb);

                                let wij_a = rect_map.wrap_offset(ij_a);
                                let wij_b = rect_map.wrap_offset(ij_b);

                                assert_eq!(wij_a, wij_b);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Tests value construction
    #[test]
    fn construction_test() {
        for (start, dim) in START_END {
            let rect_map = RectMetadata::from_start_dim((*start).into(), (*dim).into())
                .build(|h| h.x * 1000 + h.y);

            for (h, v) in rect_map.iter() {
                assert_eq!(h.x * 1000 + h.y, *v);
            }
        }
    }
}
