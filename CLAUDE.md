# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Build
cargo build

# Run tests
cargo test

# Run a single test
cargo test test_fmm

# Run an example
cargo run --example bidirectional

# Check without building
cargo check
```

## Architecture

This is a **Social Force Model (SFM)** pedestrian simulation library in Rust. The SFM computes forces that drive pedestrians toward their destinations while avoiding obstacles and other pedestrians.

### Core pipeline

1. **Field construction** (`src/field.rs`): Use `FieldBuilder` to define a simulation environment by adding obstacles (`Rect`, `Circle`, `Polygon`, `Line` shapes) and waypoints (destination targets). Calling `.build()` runs the Fast Marching Method (FMM) to precompute distance maps.

2. **Simulation loop** (`src/simulator.rs`): `Simulator` holds a `Field` and a list of `Pedestrian`s. Each `tick()` computes three forces per pedestrian and integrates velocity/position:
   - **Destination force**: derived from the waypoint distance map gradient, drives pedestrians toward their target waypoint.
   - **Pedestrian force**: repulsion between agents using an elliptical potential based on anticipated collision (accounts for relative velocity).
   - **Obstacle force**: repulsion from walls derived from the obstacle distance map gradient.

3. **Field internals** (`src/utils/`):
   - `fmm.rs`: Fast Marching Method on a 2D grid — propagates distances from seed cells (value `0.0`) through a `slowness` map using a min-heap. Obstacles use `f32::INFINITY` slowness.
   - `filters.rs`: Sobel filter for computing spatial gradients of a grid at sub-cell positions.
   - `interpolate.rs`: Bilinear interpolation for sampling continuous positions from discrete grids.
   - `rasterize.rs`: Converts shapes (line, rect, circle, polygon) into grid cells.

4. **Shapes** (`src/shape.rs`): `Shape` trait with implementations `Line`, `Rect`, `Circle`, `Polygon`. All coordinates use real-world units (meters); shapes are scaled by `grid_spacing` when rasterizing.

5. **Visualizer** (`src/visualizer/mod.rs`): Stub for recording frames and saving GIF/PNG animations. Uses the `image` and `imageproc` crates.

### Key data types

- `Array2<f32>` (ndarray) — all grid maps (distance, slowness)
- `Vec2` (glam) — all 2D spatial coordinates and vectors
- `Field.obstacle_distance_map`: distance from each cell to nearest obstacle
- `Field.waypoint_distance_maps`: one distance map per waypoint ID (BTreeMap keyed by `u32`)
- `Pedestrian.target_id`: the waypoint ID the pedestrian is navigating toward
- `UNSET = 1e5`: sentinel value for uninitialized distance map cells

### Coordinate convention

- World coordinates are in meters (x = horizontal, y = vertical)
- Grid arrays use `(row, col)` = `(y, x)` indexing (row-major, ndarray convention)
- `FieldBuilder::new(size: Vec2, grid_spacing)` — `size` is `(width, height)` in meters
