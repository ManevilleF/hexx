# CHANGELOG

## [Unreleased]

### Algorithms

* Added unit tests for `a_star`, `range_fov` and `field_of_movement` (#XXX)

## 0.26.0

### Dependencies

* Bumped `glam` to 0.33 (#248)
* Bumped `bevy_reflect`, `bevy_platform` and `bevy_ecs` optional dependencies to 0.20 (#248)
* Bumped `bevy` dev-dependency to 0.20 (#248)
* Bumped `bevy-inspector-egui` dev-dependency to 0.38 (#248)

### Mesh generation

* (**BREAKING**) `HeightMapMeshBuilder` closure options no longer require `'static` closures, allowing to borrow local data. The builder has a new `'c` lifetime parameter (#248)
* (**BREAKING**) `HeightMapMeshBuilder::with_default_height` no longer overrides `with_fringe_heights`, which now always takes precedence (#248)
* (**BREAKING**) `MeshInfo::with_scale` now corrects normals for non uniform scales, which affects the `with_scale` option of all mesh builders (#248)
* Added `MeshInfo::cheap_hexagonal_column_at` for a custom vertical range (#248)
* Fixed `HeightMapMeshBuilder` side quads being offset twice by `HexLayout::origin` (once with `center_aligned`) (#248)
* Fixed `HeightMapMeshBuilder` side quad normals pointing away from the world origin instead of their column (#248)
* Fixed `HeightMapMeshBuilder` side quads having invalid UVs when all heights are equal (#248)
* Fixed `Quad::new` producing NaN normals when its corners sum to zero (#248)
* `HeightMapMeshBuilder` computes hexagon edge corners once per build (#248)

### Storage

* (**BREAKING**) Renamed `RectMetadata::build_default_parralel` to `RectMetadata::build_default_parallel` (#248)
* (**BREAKING**) `RombusMap::new`, `RombusMap::new_parallel` and `RectMap` construction now panic when the element count overflows `u32` instead of silently wrapping (#248)
* Added `HexStore` default methods (#248):
  * `contains()`
  * `replace()`
* `RectMetadata` is now `Copy` (#248)
* `WrapStrategy` implements `facet::Facet` (#248)

### Misc

* Replaced `cargo-sync-readme` with `cargo-rdme` for README generation (#249)
* Rewrote `CONTRIBUTING.md` (#249)
* Updated CI workflows and added Dependabot (#249)
* Added `Hex::range_count_usize` (#248)
* Fixed `HexBounds::hex_count` and `Hex::range` lengths overflowing `u32` for large radiuses (#248)
* Fixed `shapes::{parallelogram, pointy_rectangle, flat_rectangle, rombus}` iterator lengths for reversed and large bounds (#248)
* Improved documentation (#248):
  * `MeshInfo` `u16` index limit and `HeightMapMeshBuilder` chunking
  * `HexStore` implementors and dense storage maximum sizes
  * `Hex::range_count` overflow threshold and `Hex::as_u64` sort order
  * `facet` feature coverage

## 0.25.0

* rename `siwzzle` to `swizzle` (#245)
* Bump `rand` dev dependency (#244)
* Bevy 0.19 support (#242)
 * Note that in Bevy 0.19 types cannot derive both `Component` and `Resource`,
   so the types with both have had their derives removed. If you used these you
   need to make your own wrapper types.
* Fix typos in documentation comments (#241)

## 0.24.0

* Added `RectMap` storage for rectangular dense hex maps (#227)
* Bevy 0.18 support (#238)
* `rayon` support for Map storages (#234, #239, #240):
  * `HexagonalMap::new_parallel`
  * `HexModMap::new_parallel`
  * `RombusMap::new_parallel`
  * `RectMap::new_parallel`
* Fix `shapes` example (#235 #236)
* Improvements on benchmarks (#239)
* Hex conversion benchmarks (#240)
* `RectMap` benchmarks (#240)
* `bevy_platform` and `bevy_ecs` optional dependencies do not use default features (#240)

## 0.23.0

* Partial `facet` support (#222)
* Bump `bevy_egui` and `bevy_inspector_egui` dev-dependencies (#222)
* Fix `mesh_builder` and `heightmap_builder` examples (#233)
* Added `bevy_ecs` feature (#233, #227)

## 0.22.0

* Removed `Reflect` derive from `PlaneMeshBuilder` and `ColumnMeshBuilder` as it does not support reflecting reference members
* Bumped `glam` to 0.30
* Bumped `bevy` dev-dependency to 0.17
* Updated examples to use `bevy` 0.17
* Added euclidean norm methods:
  - `Hex::euclidean_distance_to` (#226)
  - `Hex::squared_euclidean_distance_to` (#229)
  - `Hex::squared_euclidean_length` (#229)
  - `Hex::euclidean_length` (#229)
* Added `Hex::circular_range` (#226)
* Rust 2024 edition (#225)
* Added `HexBounds::corners` method (#223)
* Additional clippy lints (#228)

## 0.21.0

* Bumped dev-dependencies
* Bumped `bevy` dev-dependency to 0.16 (#211)
* Updated examples to use `bevy` 0.16 (#211)
* Added [`HexModMap`] storage map, using 1D array internal storage (#218, #215)
* Added `bevy_platform` feature to enable `bevy_platform` dependencies (#216)
* Added `bevy` feature to enable both `bevy_platform` and `bevy_reflect` (#216)
* Fixed `HexBounds::from_iter` and `HexBounds::from_min_max` calculation (#217)
* Rust 1.87 clippy fixes (#220)

## 0.20.0

### HexLayout

* (**BREAKING**) `HexLayout` Y axis is no longer inverted by default (#187)
* `HexLayout` builder patter (#187)
* (**BREAKING**) `HexLayout` removed the `invert_x` and `invert_y` fields (#190)
* (**BREAKING**) `HexLayout` `hex_size` field is now `scale` (#190)
* Added the following `HexLayout` methods: (#190)
  - `transform_point`
  - `transform_vector`
  - `inverse_transform_point`
  - `inverse_transform_vector`
  - `invert_x`
  - `invert_y`
* Added `HexLayout::with_rect_size` to construct hexagons matching sprite dimensions (#194)
* Added `hex_edge_corners` utility method (#170)

### Mesh generation (#170, #198)

* (**BREAKING**)`ColumnMeshBuilder` can now disable some side quads
* (**BREAKING**) `ColumnMeshBuilder` and `PlaneMeshBuilder` now use a centralized
`FaceOptions` for UV and inset options
* Added `PlaneMeshBuilder::with_face_options` builder method
* Added `Face::apply_options` taking a `FaceOptions` parameter
* Renamed `Quad::from_bottom` to `Quad::new`
* Added a new `HeightMapMeshBuilder` with its associated `heightmap_builder` example

### Storage

* Fixed `HexagonalMap` access returning values for indices out of bounds.
* (**BREAKING**) Moved common methods of storage structs to a `HexStore` trait.
* `std::collections::HashMap<Hex, T>` implements `HexStore`
* All `HexStore` types now have the following methods:
  * `values()` which iterates on the stored values
  * `values_mut()` which iterates mutably on the stored values
  * (**BREAKING**) `iter()` which iterates on the key value pairs
  * (**BREAKING**) `iter_mut()` which iterates on the key value pairs with mutable reference to the value
* Added the followin `HexagonalMap` methods:
  * `len()`
  * `is_empty()`

## Misc

* (**BREAKING**) `HexOffsetMode` now has only 2 variants `Even` and `Odd`
* (**BREAKING**) `Hex::to_offset_coordinates` and `Hex::from_offset_coordinates`
  take a new `HexOrientation` parameter (#189)
* Added `world_unit_vector` methods to `EdgeDirection` and `VertexDirection` (#190)
* Orientation matrices are now `glam::Mat2` (#191)
* Added a `resolutions_grid` example (#199)
* `HexOrientation` implements `std::ops::Not` (#199)
* Improve documentation on bevy mesh generation (#200)

## 0.19.1

* Fix: `Hex::rectiline_to` not reaching the `end` parameter (#188)
* Examples clippy fixes (#188)

## 0.19.0

* Fix: CI failures with `dynamic_linking` (#184)
* Bump `bevy` dependency to 0.15 (#181, #182)
* Bump `glam` dependency to 0.29 (#181)
* Bump `bevy_egui` dev dependency to `0.31` (#180, #181)
* Bump `bevy_inspector_egui` dev dependency to `0.28` (#180, #181)

## 0.18.0

* Fix `unexpected_cfgs` check complaining about `spirv` arch
* Added `Hex::as_u64` and `Hex::from_u64` (#169)
* Bumped `bevy` to 0.14.x (#173)
* Bumped bevy ecosystem dependencies (#173)
* Updated examples (#173)
* Added a 3d picking exampe (#177)

## 0.17.0

* Added `HexagonalMap` storage structure for dense, hexagon shaped maps (#163)
* Added `RombusMap` storage structure for dense, rombus shaped maps (#164)
* Update `field_of_movement` to use `HexagonalMap` (#163)
* Added `shapes::rombus` (#163)
* Improved performance `Hex` ring compute methods (#165)
* Improved performance `Hex` edge/wedge compute methods (#165)
* Added `shapes` example (#166)
* Added shape parameter structs in `shapes` module (#166)
* Added `Hex::rectiline_to` (#167)
* Added `HexLayout::all_edges_cordinates` (#167)
* Added `DirectionWay::map` (#167)
* (**BREAKING**) Removed the following ambiguous const values: (#167)
  * `Hex::Z`
  * `Hex::NEG_Z`
  * `Hex::AXES`
  * `Hex::AXES`
* Added axis pair consts as:
  * `Hex::INCR_X`
  * `Hex::INCR_Y
  * `Hex::INCR_Z`
  * `Hex::DECR_X`
  * `Hex::DECR_Y
  * `Hex::DECR_Z`

## 0.16.1

* Derived `PartialEq` and `Eq` for `HexBounds` (#160)
* Derived `PartialEq` and `Eq` on `DoubledHexMode` and `OffsetHexMode` (#160)
* Fixed Wrong associated const values for `EdgeDirection` (#162)
* Fixed Wrong associated const values for `VertexDirection` (#162)

## 0.16.0

* Removed methods deprecated in previous versions
* Added `z` field in the `Debug` impl of `Hex` (#156)
* Added `xyz` fields in the `Debug` impl of directions (#156)
* (**BREAKING**) Hex neighbors are now following a clockwise order (#157)
* (**BREAKING**) Hex diagonal neighbors are now following a clockwise order (#157)
* Added new `hex_area` example (#157)
* Removed deprecated `ser_de` feature, use `serde` instead

### New grid utilities (#154)

* Added new `grid` feature gate
* Added `GridVertex` and `GridEgde` types, representing oriented grid vertices
and edges

### New directions (#156, #157)

* (**BREAKING**) Hex edge and diagonal neighbors are now following a clockwise order
* (**BREAKING**) Direction types are now following a clockwise order
* (**BREAKING**) Renamed `Direction` to `EdgeDirection`, and is no longer an enum.
Instead of the oriented variants use associated const values:
  * `Direction::TopRight` -> `EdgeDirection::FLAT_TOP_RIGHT` or `EdgeDirection::POINTY_RIGHT`
  * `Direction::Top` -> `EdgeDirection::FLAT_TOP` or `EdgeDirection::POINTY_TOP_RIGHT`
  * `Direction::TopLeft` -> `EdgeDirection::FLAT_TOP_LEFT` or `EdgeDirection::POINTY_TOP_LEFT`
  * `Direction::BottomLeft` -> `EdgeDirection::FLAT_BOTTOM_LEFT` or `EdgeDirection::POINTY_LEFT`
  * `Direction::Bottom` -> `EdgeDirection::FLAT_BOTTOM` or `EdgeDirection::POINTY_BOTTOM_LEFT`
  * `Direction::BottomRight` -> `EdgeDirection::FLAT_BOTTOM_RIGHT` or `EdgeDirection::POINTY_BOTTOM_RIGHT`
* (**BREAKING**) Renamed `DiagonalDirection` to `VertexDirection`, and is no
longer an enum. Instead of the oriented variants use associated const values:
  * `DiagonalDirection::Right` -> `VertexDirection::FLAT_RIGHT` or `VertexDirection::POINTY_BOTTOM_RIGHT`
  * `DiagonalDirection::TopRight` -> `VertexDirection::FLAT_TOP_RIGHT` or `VertexDirection::POINTY_TOP_RIGHT`
  * `DiagonalDirection::TopLeft` -> `VertexDirection::FLAT_TOP_LEFT` or `VertexDirection::POINTY_TOP`
  * `DiagonalDirection::Left` -> `VertexDirection::FLAT_LEFT` or `VertexDirection::POINTY_TOP_LEFT`
  * `DiagonalDirection::BottomLeft` -> `VertexDirection::FLAT_BOTTOM_LEFT` or `VertexDirection::POINTY_BOTTOM_LEFT`
  * `DiagonalDirection::BottomRight` -> `VertexDirection::FLAT_BOTTOM_RIGHT` or `VertexDirection::POINTY_BOTTOM`
* Fixed angle inconsistencies in both direction types
* (**BREAKING**) Removed `HexOrientation::direction_angle` method

### Mesh generation overhaul (#152)

* Added new `MeshInfo` methods:
  * `with_scale`
  * `with_uv_scale`
  * `centroid`
  * `uv_centroid`
* (**BREAKING**) Changed the way `ColumnMeshBuilder` generates quad to be consistent
with hexagonal faces
* (**BREAKING**) Changed inner `ColumnMeshBuilder` fields, but the builder API was
kept consistent
* Fixed the way `ColumnMeshBuilder` generate the hexagonal caps, which could behave
strangely with non center aligned layout
* Added a `mesh::utils` modules for primitive shape management
* Added `ColumnMeshBuilder::with_sides_uv_options_fn` for block based options setting
* Added mesh insetting options:
  * `ColumnMeshBuilder::with_caps_inset_options` to inset the column hexagonal faces
  * `ColumnMeshBuilder::with_sides_inset_options` to inset the column side quads
  * `PlaneMeshBuilder::with_inset_options` to inset the hexagonal face

## 0.15.0

* Bumped `bevy`, `bevy_egui` and `bevy_inspector_egui` dev dependencies
* Bumped `glam` to 0.25
* Dropped MSRV

## 0.14.0

* Defined MSRV to be 1.72.1 (#145)
* Made internal `HexOrientationData` matrices `const` (#145)
* (**BREAKING**) Fixed `uv` generation for planes and columns (#145):
  * UV coords, by default, will be correctly wrapped between (0, 0) and (1, 1)
* `MeshInfo::cheap_hexagonal_column` now returns a mesh with 12 vertices (#145)
* Added gizmos to `mesh_builder` example (#145)

### Deprecations

* Deprecated `UVOptions::quad_default` in favor of `UVOptions::new` (#145)
* Deprecated `UVOptions::cap_default` in favor of `UVOptions::new` (#145)

## 0.13.0

### algorithms

* (**BREAKING**) `a_star` `cost` function parameter now takes two adjacent `Hex`
nodes instead of one, allowing for more use cases (#130, #128)
* Fixed `field_of_movement` algorithm (#142, #127)

### Dependencies

* Bumped `bevy_inspector_egui` dev dependency (#129)
* Added `bevy_egui` dev dependency (#143)

### Examples

* Added a `sprite_sheet` bevy example (#135)
* Improved `mesh_builder` example (#143)

### Additions

* Added `HexLayout::rect_size` method (#135)
* Added `ColumnMeshBuilder::center_aligned` option (#139)
* Added `PlaneMeshBuilder::center_aligned` option (#139)
* Added `Hex::to_array_f32` utility method (#141)
* Added `Hex::to_cubic_array_f32` utility method (#141)
* Added `HexLayout::fract_hex_to_world_pos` method (#141, #138, #140)
* Added `HexLayout::world_pos_to_fract_hex` method (#141, #138, #140)
* Added `HexOrientationData::forward` method (#141)
* Added `HexOrientationData::inverse` method (#141)
* Added coordinate expressive const values for `Direction` (#144)
* Added coordinate expressive const values for `DiagonalDirection` (#144)

### Mesh generation

* `ColumnMeshBuilder` now accepts custom `UvOptions` for each 6 sides (#143)
  * Added `ColumnMeshBuilder::with_multi_sides_uv_options` method (#143)
* `UVOptions` changes:
  * (**BREAKING**) changed `flip_x` and `flip_y` fields to `flip` BVec2 (#143)
  * Added `rect` field, to remap the coordinates in specific sections (#143)
  * Added `with_rect` builder method (#143)
  * Changed the order of operations in `alter_uvs` (#143)
* (**BREAKING**) Fixed quad generation which had upside down uvs (#143)

### Deprecations

* Deprecated `MeshInfo::hexagonal_plane` in favor of `PlaneMeshBuilder` (#139)

## 0.12.0

* Added `PlaneMeshBuilder::with_scale` option to scale generated mesh (#121)
* Added `PlaneMeshBuilder::with_rotation` option to rotate generated mesh (#121)
* Added `ColumnMeshBuilder::with_scale` option to scale generated mesh (#121)
* Added `ColumnMeshBuilder::with_rotation` option to rotate generated mesh (#121)
* Mesh transformation follow the SRT order of operations (#121)
* Bumped `bevy` deps to 0.12.x (#123)

## 0.11.0

* Reduced vertice and tri count of mesh generation (#119)
* Use of built-in rust f32 consts instead of custom ones (#113)
* Fix clippy warnings of rust 1.72.0 (#114)
* Added rustfmt config file (#114)
* Fixed `PartialOrd` impl for `a_star` `Node`
* Bumped `bevy_inspector_egui` dev dependency to 0.20

## 0.10.0

* Examples use camera viewport to retrieve cursor world position (#112)
* (**BREAKING**) `Hex::round` now takes a `[f32; 2]` parameter instead of
`(f32, f32)` (#112)
* `HexLayout` now has the option to invert `Hex` x and y axis (#110, #112)
* (**BREAKING**) `Hex::y` axis now correctly points towards the negative world/
pixel/screen `y` coordinates

## 0.9.2

* Fixed some documentation on `Direction` (#111)
* Improved `Hex::round` function and performance (#111)
* `hex_grid` example now shows the hexagon coordinates (#111)

## 0.9.1

* Fixed column mesh normals not being normalized (#108, #109)

## 0.9.0

* Bumped `glam` dependency to 0.24
* Bumped `bevy_reflect` optional dependency to 0.11
* Bumped `bevy` dev dependency to 0.11
* Renamed `fov` example to `field_of_view`
* Removed deprecated methods:
  * `HexOrientation::flat()` deprecated since 0.7.0 in favor of `HexOrientation::Flat`
  * `HexOrientation::pointy()` deprecated since 0.7.0 in favor of `HexOrientation::Pointy`

## 0.8.0

* Added [hexmod](https://observablehq.com/@sanderevers/hexmod-representation)
representation support:
  * `Hex::to_hexmod_coordinates`
  * `Hex::from_hexmod_coordinates`
* Added resolution system ([source](https://observablehq.com/@sanderevers/hexagon-tiling-of-an-hexagonal-grid))
  * `Hex::to_lower_res` returns the coordinates of a *big* hexagon containing the
    given hexagon, effectively reducing its resolution
  * `Hex::to_higher_res` returns the center coordinate of a *big* hexagon in a
    higher resolution
  * `Hex::to_local` returns the coordinate of an hexagon relative to the center
    of its lower resolution (bigger) hexagon
* (**BREAKING**) Removed `HexMap` utility struct:
  * The previous wrapping method was using 6 mirrors, which is not efficient withi
    large maps. The new resolution system allows finding relative positions in
    bounds in a much easier way
  * If you were using `HexMap`, you can use `HexBounds` instead
* Added wrapping methods for `HexBounds`:
  * `HexBounds::wrap` which is the equivalent of `HexMap::wrapped_hex`
  * `HexBounds::wrap_local` which returns the local wrap coordinate relative to
  the bounds
* (**BREAKING**) `Hex::range_count` now returns a `u32` instead of a `usize`
* Added examples
  * `chunks` showcasing the new resolution system
  * `merged_columns` showcasing a simple chunk system with merged meshes

## 0.7.1

* Renamed `ser_de` feature to `serde`. The `ser_de` feature will remain available
until 0.8.0 (#99)
* Added extra documentation to `MeshInfo` (#99)
* Moved the mesh module under a `mesh` feature gate, enabled by default (#99)
* Added Bevy Reflection support with `bevy_reflect` feature (#100)
* Fixed `serde` compilation error introduced in #99 (#101)
* Added `CONTRIBUTING.md` (#102)
* Split CI workflows (#102)

## 0.7.0

* Added `Hex::xrange` for excluding range coordinates (#88)
* Implemented  `PartialEq` For `HexOrientation` (#87)
* `HexOrientation` is now a two variant enum instead of a struct:
  * The inner data (matrices and rotation) are now retrievable through either:
    * `orientation_data()` method
    * `Deref` implementation
* Added conversion from angles for both `Direction` and `DiagonalDirection` (#92):
  * `Direction::from_angle`
  * `Direction::from_pointy_angle`
  * `Direction::from_flat_angle`
  * `Direction::from_angle_degrees`
  * `Direction::from_pointy_angle_degrees`
  * `Direction::from_flat_angle_degrees`
  * `DiagonalDirection::from_angle`
  * `DiagonalDirection::from_pointy_angle`
  * `DiagonalDirection::from_flat_angle`
  * `DiagonalDirection::from_angle_degrees`
  * `DiagonalDirection::from_pointy_angle_degrees`
  * `DiagonalDirection::from_flat_angle_degrees`
* Added missing `Direction::angle_degrees` method (#92)
* Added missing `DiagonalDirection::angle_degrees` method (#92)
* Added `UvOptions` for both planet and column mesh builder (#93):
  * `mesh_builder` example now uses a checker texture and showcases uv options
  * `ColumnMeshBuilder` has uv options for cap and side faces
* (**BREAKING**) All functions that previously required a borrowed `&HexOrientation`
now take an owned `HexOrientation` as the type is now `Copy` (#95)
* (**BREAKING**) Removed all functions deprecated in `0.6.0`(#94)
* Fixed `a_star` algorithm giving inconsisten paths (#96)

## 0.6.0

* Changed logo (#63)
* Drop `itertools` dependency (#58)
* (**BREAKING**) Removed deprecated `Hex::directions_to` method (#58)
* Added `MeshInfo::facing` utils method to rotate hex meshes (#65)
* Added `hex` utils function to create an `Hex`, making it less boilerplate (#66):
  * Before: `Hex::new()`
  * Now: `hex()`
* `Hex` won't derive `Debug` or `Hash` on spirv archs (#66)
* Added `packed` feature to make `Hex` `repr(C)` (#67)
* Added an `algorithms` module with a `a_star` implementation (#69)
* Added field of view algorithms in `algorithms`:
  * `range_fov` omni-directional field of view
  * `directional_fov` directional 120 degrees field of view (`Direction`)
* Added field of movement algorithm in `algorithms`:
  * `field_of_movement` provides the available range of field of movement given
  a `budget` of movement and a movement `cost`
* Renamed rotation functions to follow `cw`/`ccw` terminology
(old versions deprecated) (#78)

### Directions to

The *direction_to* functions were reworked to avoid a
edge case where on some coordinates two directions can be valid (a *tie*).

* Added new `DirectionWay` type
* Added `Hex::way_to` which returns a `DirectionWay<Direction>`
* Added `Hex::diagonal_way_to` which returns a `DirectionWay<DiagonalDirection>`
* Deprecated `Hex::direction_to` in favor of `way_to`
* Deprecated `Hex::diagonal_to` in favor of `diagonal_way_to`

This type can represent the classic *Single* case (One direction) or the *Tie*. This may
seem like an over complication, but `DirectionWay<T>` implements `PartialEq<T>`, which means
you can still do this:

```rust
let a = hex(1, 0);
let b = hex(43, 12);
if a.way_to(b) == Direction::Top {
    //
}
```

But now with accurate results !

### ExactSizeIterator (#68)

* (**BREAKING**) `Hex::ring` now returns a `ExactSizeIterator` instead of a `Vec`
* (**BREAKING**) `Hex::custom_ring` now returns a `ExactSizeIterator` instead of a `Vec`

### Mesh builder (#80)

* Deprecated `MeshInfo::hexagonal_column` and `MeshInfo::partial_hexagonal_column`
* (**BREAKING**) `MeshInfo` fields use `glam` types instead of arrays of float
* Added `ColumnMeshBuilder` to create hex column meshes. This allows more customization options than the previous way:
  * Rotation
  * Offset
  * Sides subdivisions
* Added `PlaneMeshBuilder` to create hex plane meshes. This allows more customization options than the previous way:
  * Rotation
  * Offset
* (**BREAKING**) Removed `MeshInfo::facing` method.
* Added `MeshInfo::rotated` method
* Added `MeshInfo::with_offset` method
* Added `MeshInfo::merge_with` method to merge two meshes

### Examples

* `hex_grid` example now uses a 2d mesh and camera (#65)
* `scroll_map` example now uses a 2d mesh and camera (#65)
* `wrap_map` example now uses a 2d mesh and camera (#65)
* Added an interactive `a_star` example (#69)

## 0.5.3

* Improved `README` examples section
* Added `Hex` swizzle methods:
  * `xx`
  * `yy`
  * `zz`
  * `yx`
  * `yz`
  * `xz`
  * `zx`
  * `zy`
* Improved CI workflow and added a check for a new entry in `CHANGELOG.md`
* Deprecated `Hex::directions_to`

## 0.5.2

* `HexMap::all_coords` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* Added `scroll_map` example
* Added `wrap_map` example

## 0.5.1

* Documentation improvements
* Added `HexMap::bounds` getter method
* Added `glam::IVec3` reexport

## 0.5.0

### ExactSizeIterator

* `Hex::range` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `Hex::line_to` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `Hex::wedge_to` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `Hex::custom_wedge_to` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `HexBounds::all_coords` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `shapes::hexagon` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `shapes::parallelogram` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `shapes::triangle` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `shapes::pointy_rectangle` now returns a `ExactSizeIterator` instead of a simple `Iterator`
* `shapes::flat_rectangle` now returns a `ExactSizeIterator` instead of a simple `Iterator`

* (**BREAKING**) `Hex::ring_edge` now returns a `ExactSizeIterator` instead of a `Vec`
* (**BREAKING**) `Hex::custom_ring_edge` now returns a `ExactSizeIterator` instead of a `Vec`
* (**BREAKING**) `Hex::custom_ring_edges` now returns an `Iterator` with an `ExactSizeIterator` item instead of a `Vec`
* (**BREAKING**) `Hex::ring_edges` now returns an `Iterator` with an `ExactSizeIterator` item instead of a `Vec`

### Additions

* Added `Hex::wedge_count` to count the amount of coordinate in a wedge
* Added `Hex::full_wedge` which returns an `ExactSizeIterator`
* Added `Hex::custom_full_wedge` which returns an `ExactSizeIterator`

### Directions

* (**BREAKING**) Removed implementation of `Direction + usize` to rotate clockwise, replaced by the shift right operator `>>`
* (**BREAKING**) Removed implementation of `DiagonalDirection + usize` to rotate clockwise, replaced by the shift right operator `>>`
* (**BREAKING**) Removed implementation of `Direction - usize` to rotate counter clockwise, replaced by the shift left operator `<<`
* (**BREAKING**) Removed implementation of `DiagonalDirection - usize` to rotate counter clockwise, replaced by the shift left operator `<<`
* Added `Hex::diagonal_neigbhor`
* Added `Hex::diagonal_neigbhor_coord`
* Added `Add<Direction>` and `AddAssign<Direction>` impls for `Hex`
* Added `Add<DiagonalDirection>` and `AddAssign<DiagonalDirection>` impls for `Hex`
* Added `Sub<Direction>` and `SubAssign<Direction>` impls for `Hex`
* Added `Sub<DiagonalDirection>` and `SubAssign<DiagonalDirection>` impls for `Hex`
* Added `Mul<i32>` for `Direction` returning its `Hex` vector multiplied
* Added `Mul<i32>` for `DiagonalDirection` returning its `Hex` vector multiplied

### Miscellaneous

* Deprecated `Hex::to_array3` in favor of `Hex::to_cubic_array`
* Made most modules public but kept the wildcard exports at the crate root
* Bump `bevy` dev dependenvy to `0.10` and updated the examples
* Bump `glam` to `0.23`

## 0.4.2

* Fixed `conversion` module was private (#42)
* Fixed `Hex::line_to` returning `(0, 0)` when both ends are identical (#43)

## 0.4.1

### Fix

* Fixed `Product` impl for `Hex` which is always returning (0, 0)

### Additions

* Added `Hex::min` method
* Added `Hex::max` method
* Added `Hex::signum` method
* Added `Hex::dot` method
* Added `Hex::from_slice` method
* Added `Hex::write_to_slice` method
* Added `Hex::dot` method

### Impls

* Added `BitOr` implementations for `Hex`
* Added `BitXor` implementations for `Hex`
* Added `BitAnd` implementations for `Hex`
* Added `Shr` implementations for `Hex`
* Added `Shl` implementations for `Hex`

## 0.4.0

### Directions

* Added `DiagonalDirection` enum with identical features as `Direction`
* Added `Direction::diagonal_left` to retrieve the counter clockwise `DiagonalDirection` neighbor
* Added `Direction::diagonal_right` to retrieve the clockwise `DiagonalDirection` neighbor
* Added `DiagonalDirection::direction_left` to retrieve the counter clockwise `Direction` neighbor
* Added `DiagonalDirection::direction_right` to retrieve the clockwise `Direction` neighbor
* Implement `Neg` for `Direction` to compute the opposite direction
* Implement `Neg` for `DiagonalDirection` to compute the opposite direction
* Implement `Add<usize>` for `Direction` to rotate the direction clockwise
* Implement `Add<usize>` for `DiagonalDirection` to rotate the direction clockwise
* Implement `Sub<usize>` for `Direction` to rotate the direction counter clockwise
* Implement `Sub<usize>` for `DiagonalDirection` to rotate the direction counter clockwise

### Rings

* Added new ring methods:
  * `Hex::rings`
  * `Hex::custom_rings`
  * `Hex::ring_edge`
  * `Hex::custom_ring_edge`
  * `Hex::ring_edges`
  * `Hex::custom_ring_edges`
  * `Hex::cached_ring_edges`
  * `Hex::cached_custom_ring_edges`
  * `Hex::wedge`
  * `Hex::wedge_to`
  * `Hex::custom_wedge`
  * `Hex::custom_wedge_to`
  * `Hex::corner_wedge`
  * `Hex::corner_wedge_to`
* (**BREAKING**) `Hex::custom_spiral_range` now takes a `Iterator<Item = u32>` as range and returns an iterator
* (**BREAKING**) `Hex::spiral_range` now takes a `Iterator<Item = u32>` as range and returns an iterator

### Bounds

* Added `HexBounds` utility struct
* `HexMap` now uses `HexBounds`
* Added `bounds()` iterator util, to compute bounds from multiple hex coordinates

### Misc

* Added `Hexx:to_array` method
* Added `Hexx:to_array3` method
* Added `From<Direction>` impl for `Hex`
* Added `From<DiagonalDirection>` impl for `Hex`
* (**BREAKING**) Grouped all iterator extensions (`MeanExt` and `CenterExt`) in a common `HexIterExt` trait
* `Direction::rotate_left` is now `const`
* `Direction::rotate_right` is now `const`
* `DiagonalDirection::rotate_left` is now `const`
* `DiagonalDirection::rotate_right` is now `const`

## 0.3.0

### Fix

* `Hex::ring` did not work properly with offset coordinates

### Examples

* Added `3d_columns` example

### Division

* (**BREAKING**) Rework `Hex` `Div` impls to respect expected `length`

### Direction

* Added angle methods to `Direction`:
  * `angle_flat` for radian angle in flat orientation
  * `angle_flat_degrees` for degrees angle in flat orientation
  * `angle_pointy` for radian angle in pointy orientation
  * `angle_pointy_degrees` for degrees angle in pointy orientation
  * `angle` for radian angle in a given orientation
* (**BREAKING**) rotated order of `Direction` enum and `Hex::ALL_NEIGHBORS` by 1 to the left, `TopRight` is now the first as `BottomRight` is now last
* Added `left` and `right` methods to `Direction` to get the next direction clockwise and counter clockwise
* Added `rotate_left` and `rotate_right` methods to `Direction` to rotate the direction clockwise and counter clockwise by a custom amount

### New features

* Added `lerp` method to `Hex`
* Added `cached_rings` and `cached_custom_rings` to `Hex` for rings pre-computation
* (**BREAKING**) renamed `Hex::rotate_left` to `Hex::left` and made it `const`
* (**BREAKING**) renamed `Hex::rotate_right` to `Hex::right` and made it `const`
* (**BREAKING**) renamed `Hex::rotate_left_around` to `Hex::left_around` and made it `const`
* (**BREAKING**) renamed `Hex::rotate_right_around` to `Hex::right_around` and made it `const`
* Added `Hex::rotate_left` to rotate counter clockwise by a custom amount
* Added `Hex::rotate_left_around` to rotate counter clockwise by a custom amount and center
* Added `Hex::rotate_right` to rotate clockwise by a custom amount
* Added `Hex::rotate_right_around` to rotate clockwise by a custom amount and center

### Iterator extensions

* Added `average` method for `Hex` iterators to compute their mean value
* Added `center` method for `Hex` iterators to compute their centroid value

### Conversions

* Added `as_ivec2` method to `Hex`
* Added `as_ivec3` method to `Hex`
* Added `as_vec2` method to `Hex`

### Misc

* (**BREAKING**) Removed arbitraty `Display` impl for `Hex`
* Implemented `Rem<Hex>` for `Hex`
* Implemented `RemAssign<Hex>` for `Hex`
* Implemented `Rem<i32>` for `Hex`
* Implemented `RemAssign<i32>` for `Hex`
* Implemented `Sum` for `Hex`
* `Hex::neighbor` is now `const`
* `Hex::distance_to` is now `const`
* `Hex::unsigned_distance_to` is now `const`
* Improved length/distance computation to avoid overflow
* Added `Hex::abs` method

## 0.2.0

* Improved docs
* Improved example
* Added conversion from and to *doubled* coordinates
* Added conversion from and to *offset* coordinates

## 0.1.1

* `bevy` dev dependency fix

## 0.1.0

First version
