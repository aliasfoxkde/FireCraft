# Texture, Blend Mode, and Flatten Selection Fixes

**Date:** 2026-12-18  
**Priority:** Critical  
**Status:** In Progress

## Critical Bugs Identified

### 1. Blend Mode Rendering Bug (CRITICAL)

**Problem:** When any object has a non-Normal blend mode (Multiply, Darken, etc.), the entire canvas rendering breaks:
- The code rasterizes the ENTIRE document into one bitmap when `has_blend` is true
- Then it only draws selected objects on top of that rasterized image
- Non-selected objects are not drawn at all in the per-object loop
- This causes inconsistent results: noise on some layers, missing textures on others

**Root Cause:** `app/src/canvas.rs:3426-3480`
```rust
if has_blend {
    // Rasterizes entire document
    let rgba = crate::formats::rasterize(&comp_doc);
    // Draws it as background
    painter.image(tex.id(), ...);
}

for (li, layer) in doc.page().layers.iter().enumerate() {
    for (oi, obj) in layer.objects.iter().enumerate() {
        if has_blend && !layer.is_web_layer {
            // ONLY draws selected objects, skips everything else!
            if !preview_mode && app.selected_layer == li && app.is_selected(oi) {
                draw_obj(...);
            }
            continue;  // <-- BUG: skips non-selected objects
        }
        // ... normal rendering for non-blend layers
    }
}
```

**Impact:**
- Setting Multiply on one object breaks the entire canvas
- Textures disappear from non-selected objects
- Inconsistent visual results across layers

**Fix Required:**
- Remove the "rasterize entire document" approach
- Apply blend modes per-object during normal rendering
- Each object with a blend mode should composite with objects below it

### 2. Flatten Selection Removes Textures (HIGH)

**Problem:** When flattening selected objects to bitmap, textures (FillTexture) are lost.

**Root Cause:** `app/src/formats.rs:1908` - `rasterize_selection` calls `draw_obj_depth` which may not handle textures properly.

**Impact:**
- Flattening removes visual texture information
- Users lose wood grain, parchment, etc. after flatten

**Fix Required:**
- Ensure `draw_obj_depth` renders textures correctly
- Test flatten with all texture types

### 3. Flatten Selection Not Visible in Context Menu (MEDIUM)

**Problem:** "Flatten Selection" is buried under "More Options" submenu, not directly visible.

**Root Cause:** `app/src/canvas.rs:2361` - placed in submenu instead of main context menu.

**Impact:**
- Users can't find the feature easily
- Poor discoverability

**Fix Required:**
- Move "Flatten Selection" to main context menu when multiple objects are selected
- Keep it in submenu only when single object is selected

## Texture and Vector Graphics Enhancement Plan

### Current State

**Existing Textures (8 types):**
- None, Grain, Parchment, Lines, Grid, Wood, Canvas, Dots

**Existing Gradients:**
- Linear, Radial, Angular with multi-stop support

**Missing:**
- Metal, Stone, Marble, Fabric, Water, Fire, Smoke
- Advanced vector patterns (procedural textures)
- Texture controls (scale, rotation, opacity, blend mode)
- Vector graphics for wood grain, metal surfaces, etc.

### Proposed Enhancements

#### Phase 1: Fix Critical Bugs (Immediate)
1. Fix blend mode rendering bug
2. Fix flatten selection texture loss
3. Improve flatten selection discoverability

#### Phase 2: Expand Texture Library (Short-term)
1. Add 10+ new texture types:
   - Metal (brushed, polished, rusted)
   - Stone (granite, marble, sandstone)
   - Fabric (denim, silk, linen)
   - Water (ripples, waves, caustics)
   - Fire, Smoke, Clouds
   - Noise patterns (Perlin, simplex)

2. Add texture controls:
   - Scale (0.1x to 10x)
   - Rotation (0-360°)
   - Opacity (0-100%)
   - Blend mode (Normal, Multiply, Overlay, etc.)
   - Tiling (repeat, mirror, reflect)

3. Add texture presets:
   - Wood: Oak, Maple, Mahogany, Pine
   - Metal: Steel, Copper, Gold, Silver
   - Stone: Marble, Granite, Slate

#### Phase 3: Vector Graphics Enhancement (Medium-term)
1. Procedural vector patterns:
   - Wood grain (spline-based)
   - Metal surfaces (anisotropic highlights)
   - Fabric weave (thread patterns)
   - Stone texture (cracks, veins)

2. Advanced gradient controls:
   - Noise-based gradients
   - Turbulence
   - Distortion maps

3. Vector texture generation:
   - Generate SVG patterns from parameters
   - Export as reusable symbols

#### Phase 4: Integration and Polish (Long-term)
1. Texture library browser panel
2. Texture preview thumbnails
3. Texture import/export (PNG, SVG)
4. Performance optimization for real-time preview
5. GPU acceleration for texture rendering

## Implementation Tasks

### Task 1: Fix Blend Mode Rendering (CRITICAL)
**File:** `app/src/canvas.rs`  
**Lines:** 3426-3480  
**Action:** Remove rasterize-everything approach, apply blend modes per-object

### Task 2: Fix Flatten Selection Textures (HIGH)
**File:** `app/src/formats.rs`  
**Function:** `rasterize_selection`, `draw_obj_depth`  
**Action:** Ensure textures are rendered during rasterization

### Task 3: Improve Flatten Selection UX (MEDIUM)
**File:** `app/src/canvas.rs`  
**Lines:** 2361  
**Action:** Move to main context menu when multiple objects selected

### Task 4: Expand Texture Library (Phase 2)
**Files:** 
- `app/src/doc/mod.rs` - Add FillTexture variants
- `app/src/formats.rs` - Add texture rendering
- `app/src/panels/properties.rs` - Add texture controls UI

### Task 5: Add Vector Graphics Patterns (Phase 3)
**Files:**
- `app/src/doc/patterns.rs` (new) - Procedural pattern generation
- `app/src/formats.rs` - Render vector patterns

## Testing Requirements

1. **Blend Mode Tests:**
   - Test each blend mode (Multiply, Darken, Screen, etc.)
   - Verify textures are preserved
   - Test with multiple objects and layers

2. **Flatten Selection Tests:**
   - Flatten objects with textures
   - Verify textures are preserved
   - Test with all texture types

3. **Texture Rendering Tests:**
   - Test each texture type
   - Verify scale, rotation, opacity controls
   - Test texture presets

4. **Performance Tests:**
   - Measure rendering time with textures
   - Test with 100+ objects
   - Verify no memory leaks

## Success Criteria

1. ✅ Blend modes work correctly without breaking canvas
2. ✅ Flatten selection preserves textures
3. ✅ Flatten selection is easily discoverable
4. ✅ 10+ new texture types available
5. ✅ Texture controls (scale, rotation, opacity) work
6. ✅ Vector graphics patterns render correctly
7. ✅ All tests pass
8. ✅ Performance is acceptable (< 16ms per frame)

## Risk Assessment

**High Risk:**
- Blend mode fix could break existing documents
- Texture rendering could impact performance

**Mitigation:**
- Comprehensive test suite
- Performance benchmarks
- Gradual rollout with feature flags

## Timeline

- **Day 1:** Fix critical bugs (blend mode, flatten)
- **Week 1:** Expand texture library
- **Week 2:** Add vector graphics patterns
- **Week 3:** Integration and polish
- **Week 4:** Testing and release

## Next Steps

1. Fix blend mode rendering bug immediately
2. Fix flatten selection texture loss
3. Improve flatten selection discoverability
4. Create texture enhancement plan
5. Begin texture library expansion